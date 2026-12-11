use spacetimedb::{CtxDbRead, ReducerContext, Table, Timestamp, reducer};

use super::reads::OperationActor;
use super::workflow::{NOT_ACCESSIBLE, optional};
use super::{
    Operation, OperationParticipant, OperationStatus, operation, operation_participant,
    operation_role,
};

#[reducer]
fn signup_for_operation(
    ctx: &ReducerContext,
    operation_id: u64,
    role_id: Option<u64>,
    notes: Option<String>,
) -> Result<(), String> {
    let (actor, operation) = caller_and_operation(ctx, operation_id)?;
    if !actor.in_audience(ctx.db_read_only(), &operation) {
        return Err(NOT_ACCESSIBLE.into());
    }
    let notes = optional(notes, 5000, "signup notes")?;
    let table = ctx.db.operation_participant();
    let existing = table
        .signup_key()
        .find(OperationParticipant::key(operation_id, actor.user_id()));
    if let Some(row) = existing.as_ref().filter(|row| row.signed_off_at.is_none()) {
        return if row.role_id == role_id && row.notes == notes {
            Ok(())
        } else {
            Err("already signed up for this operation".into())
        };
    }
    if !before_start(ctx, &operation) || past_rsvp(ctx, &operation) {
        return Err("operation signups are closed".into());
    }
    if existing.as_ref().is_some_and(|row| {
        row.signed_off_at
            .is_some_and(|at| at >= operation.starts_at)
    }) {
        return Err("this signup can no longer be reactivated".into());
    }
    require_available_role(ctx, operation_id, role_id)?;
    if let Some(row) = existing {
        table.signup_key().update(OperationParticipant {
            role_id,
            notes,
            signed_off_at: None,
            joined_at: ctx.timestamp,
            updated_at: ctx.timestamp,
            ..row
        });
    } else {
        table.insert(OperationParticipant::new(
            operation_id,
            actor.user_id(),
            role_id,
            notes,
            ctx.timestamp,
        ));
    }
    Ok(())
}

#[reducer]
fn leave_operation(
    ctx: &ReducerContext,
    operation_id: u64,
    joined_at: Timestamp,
) -> Result<(), String> {
    let (actor, operation) = caller_and_operation(ctx, operation_id)?;
    let key = ctx.db.operation_participant().signup_key();
    let Some(signup) = key.find(OperationParticipant::key(operation_id, actor.user_id())) else {
        return if actor.in_audience(ctx.db_read_only(), &operation) {
            Ok(())
        } else {
            Err(NOT_ACCESSIBLE.into())
        };
    };
    // Leaving an existing signup can release capacity after audience access
    // changes. It cannot read the operation or act on a different participant.
    check_signup_instance(&signup, joined_at)?;
    if signup.signed_off_at.is_some() {
        return Ok(());
    }
    if !before_start(ctx, &operation) {
        return Err("operation has started; signoff is closed".into());
    }
    if past_rsvp(ctx, &operation) {
        key.update(OperationParticipant {
            signed_off_at: Some(ctx.timestamp),
            updated_at: ctx.timestamp,
            ..signup
        });
    } else {
        key.delete(signup.signup_key);
    }
    Ok(())
}

#[reducer]
fn change_operation_signup_role(
    ctx: &ReducerContext,
    operation_id: u64,
    joined_at: Timestamp,
    expected_role_id: Option<u64>,
    role_id: Option<u64>,
) -> Result<(), String> {
    let (actor, operation) = caller_and_operation(ctx, operation_id)?;
    if !actor.in_audience(ctx.db_read_only(), &operation) {
        return Err(NOT_ACCESSIBLE.into());
    }
    let key = ctx.db.operation_participant().signup_key();
    let signup = key
        .find(OperationParticipant::key(operation_id, actor.user_id()))
        .filter(|row| row.signed_off_at.is_none())
        .ok_or("an active signup is required")?;
    check_signup_instance(&signup, joined_at)?;
    if signup.role_id == role_id {
        return Ok(());
    }
    if signup.role_id != expected_role_id {
        return Err("signup role changed; reload before editing".into());
    }
    if !before_start(ctx, &operation) {
        return Err("operation has started; signup roles are locked".into());
    }
    require_available_role(ctx, operation_id, role_id)?;
    key.update(OperationParticipant {
        role_id,
        updated_at: ctx.timestamp,
        ..signup
    });
    Ok(())
}

fn caller_and_operation(
    ctx: &ReducerContext,
    operation_id: u64,
) -> Result<(OperationActor, Operation), String> {
    let actor = OperationActor::resolve(ctx.db_read_only(), ctx.sender()).ok_or(NOT_ACCESSIBLE)?;
    let operation = ctx
        .db
        .operation()
        .id()
        .find(operation_id)
        .filter(|row| {
            matches!(
                row.status,
                OperationStatus::Published | OperationStatus::InProgress
            )
        })
        .ok_or(NOT_ACCESSIBLE)?;
    Ok((actor, operation))
}

fn check_signup_instance(
    signup: &OperationParticipant,
    joined_at: Timestamp,
) -> Result<(), String> {
    if signup.joined_at != joined_at {
        return Err("signup changed; reload before retrying".into());
    }
    Ok(())
}

fn before_start(ctx: &ReducerContext, operation: &Operation) -> bool {
    operation.status == OperationStatus::Published && ctx.timestamp < operation.starts_at
}

fn past_rsvp(ctx: &ReducerContext, operation: &Operation) -> bool {
    operation
        .rsvp_deadline
        .is_some_and(|cutoff| ctx.timestamp >= cutoff)
}

fn require_available_role(
    ctx: &ReducerContext,
    operation_id: u64,
    role_id: Option<u64>,
) -> Result<(), String> {
    let Some(id) = role_id else {
        return Ok(());
    };
    let role = ctx
        .db
        .operation_role()
        .id()
        .find(id)
        .filter(|row| row.operation_id == operation_id)
        .ok_or("role is not part of this operation")?;
    if let Some(limit) = role.capacity {
        let filled = ctx
            .db
            .operation_participant()
            .by_operation_user()
            .filter(operation_id)
            .filter(|row| row.role_id == Some(id) && row.signed_off_at.is_none())
            .take(limit as usize)
            .count();
        if filled == limit as usize {
            return Err("operation role is full".into());
        }
    }
    Ok(())
}
