use std::collections::BTreeMap;

use spacetimedb::{
    CtxDbRead, ReducerContext, SpacetimeType, Table, Timestamp, ViewContext, reducer, table, view,
};

use super::reads::OperationActor;
use super::roster::seed_live_roster;
use super::workflow::{NOT_ACCESSIBLE, required};
use super::{Operation, OperationOutcome, OperationStatus, operation, operation__view};

#[table(accessor = operation_lifecycle, private)]
pub struct OperationLifecycle {
    #[primary_key]
    pub operation_id: u64,
    pub start: Option<OperationTransition>,
    pub resolution: Option<OperationTransition>,
}

#[derive(SpacetimeType)]
pub struct OperationTransition {
    pub from: OperationStatus,
    pub actor_user_id: u64,
    pub at: Timestamp,
}

#[reducer]
fn start_operation(ctx: &ReducerContext, operation_id: u64) -> Result<(), String> {
    let (row, actor_id) = managed_operation(ctx, operation_id)?;
    match row.status {
        OperationStatus::InProgress => Ok(()),
        OperationStatus::Published => {
            seed_live_roster(ctx, operation_id);
            record_transition(ctx, row, actor_id, OperationStatus::InProgress, None, None);
            Ok(())
        }
        _ => Err("only a published operation can start".into()),
    }
}

#[reducer]
fn complete_operation(
    ctx: &ReducerContext,
    operation_id: u64,
    outcome: OperationOutcome,
) -> Result<(), String> {
    let (row, actor_id) = managed_operation(ctx, operation_id)?;
    match row.status {
        OperationStatus::Completed if row.completion_outcome == Some(outcome) => Ok(()),
        OperationStatus::Completed => Err("completed operation outcome cannot be changed".into()),
        OperationStatus::InProgress => {
            record_transition(
                ctx,
                row,
                actor_id,
                OperationStatus::Completed,
                Some(outcome),
                None,
            );
            Ok(())
        }
        _ => Err("only an in-progress operation can complete".into()),
    }
}

#[reducer]
fn cancel_operation(ctx: &ReducerContext, operation_id: u64, reason: String) -> Result<(), String> {
    let (row, actor_id) = managed_operation(ctx, operation_id)?;
    let reason = required(reason, 500, "cancellation reason")?;
    match row.status {
        OperationStatus::Canceled
            if row.cancellation_reason.as_deref() == Some(reason.as_str()) =>
        {
            Ok(())
        }
        OperationStatus::Canceled => Err("cancellation reason cannot be changed".into()),
        OperationStatus::Completed => Err("completed operation cannot be canceled".into()),
        OperationStatus::Draft | OperationStatus::Published | OperationStatus::InProgress => {
            record_transition(
                ctx,
                row,
                actor_id,
                OperationStatus::Canceled,
                None,
                Some(reason),
            );
            Ok(())
        }
    }
}

fn managed_operation(ctx: &ReducerContext, operation_id: u64) -> Result<(Operation, u64), String> {
    let db = ctx.db_read_only();
    let actor = OperationActor::resolve(db, ctx.sender()).ok_or(NOT_ACCESSIBLE)?;
    ctx.db
        .operation()
        .id()
        .find(operation_id)
        .filter(|row| actor.can_manage(db, row.owner_squadron_id))
        .map(|row| (row, actor.user_id()))
        .ok_or_else(|| NOT_ACCESSIBLE.into())
}

fn record_transition(
    ctx: &ReducerContext,
    row: Operation,
    actor_id: u64,
    status: OperationStatus,
    completion_outcome: Option<OperationOutcome>,
    cancellation_reason: Option<String>,
) {
    let table = ctx.db.operation_lifecycle();
    let existing = table.operation_id().find(row.id);
    let is_existing = existing.is_some();
    let mut record = existing.unwrap_or(OperationLifecycle {
        operation_id: row.id,
        start: None,
        resolution: None,
    });
    let transition = Some(OperationTransition {
        from: row.status,
        actor_user_id: actor_id,
        at: ctx.timestamp,
    });
    if status == OperationStatus::InProgress {
        record.start = transition;
    } else {
        record.resolution = transition;
    }
    if is_existing {
        table.operation_id().update(record);
    } else {
        table.insert(record);
    }
    ctx.db.operation().id().update(Operation {
        status,
        completion_outcome,
        cancellation_reason,
        updated_at: ctx.timestamp,
        ..row
    });
}

#[derive(SpacetimeType)]
pub enum OperationResult {
    Completed(Option<OperationOutcome>),
    Canceled(Option<String>),
}

#[derive(SpacetimeType)]
pub struct VisibleOperationResult {
    pub operation_id: u64,
    pub title: String,
    pub owner_squadron_id: Option<u64>,
    pub scheduled_start: Timestamp,
    pub started_at: Option<Timestamp>,
    pub resolved_at: Option<Timestamp>,
    pub result: OperationResult,
}

#[view(accessor = operation_results, public)]
fn operation_results(ctx: &ViewContext) -> Vec<VisibleOperationResult> {
    let db = &ctx.db;
    let Some(actor) = OperationActor::resolve(db, ctx.sender()) else {
        return Vec::new();
    };
    let mut scopes = BTreeMap::new();
    db.operation()
        .starts_at()
        .filter(Timestamp::UNIX_EPOCH..)
        .filter_map(|row| {
            if !matches!(
                row.status,
                OperationStatus::Completed | OperationStatus::Canceled
            ) {
                return None;
            }
            let can_manage = *scopes
                .entry(row.owner_squadron_id)
                .or_insert_with(|| actor.can_manage(db, row.owner_squadron_id));
            let lifecycle = db.operation_lifecycle().operation_id().find(row.id);
            let resolution = lifecycle
                .as_ref()
                .and_then(|record| record.resolution.as_ref());
            // A canceled row with no recorded prior state might never have been published.
            let was_published = row.status == OperationStatus::Completed
                || resolution.is_some_and(|r| {
                    matches!(
                        r.from,
                        OperationStatus::Published | OperationStatus::InProgress
                    )
                });
            if !(can_manage || was_published && actor.in_audience(db, &row)) {
                return None;
            }
            let result = match row.status {
                OperationStatus::Completed => OperationResult::Completed(row.completion_outcome),
                _ => OperationResult::Canceled(row.cancellation_reason.filter(|_| can_manage)),
            };
            Some(VisibleOperationResult {
                operation_id: row.id,
                title: row.title,
                owner_squadron_id: row.owner_squadron_id,
                scheduled_start: row.starts_at,
                started_at: lifecycle
                    .as_ref()
                    .and_then(|record| record.start.as_ref())
                    .map(|start| start.at),
                resolved_at: resolution.map(|item| item.at),
                result,
            })
        })
        .collect()
}
