use std::collections::BTreeMap;

use spacetimedb::{
    CtxDbRead, LocalReadOnly, ReducerContext, SpacetimeType, Table, Timestamp, ViewContext,
    reducer, view,
};

use super::reads::OperationActor;
use super::runtime::{
    OperationRuntimeMember, OperationRuntimeSource, OperationRuntimeStatus,
    operation_runtime_member, operation_runtime_member__view,
};
use super::workflow::{NOT_ACCESSIBLE, optional};
use super::{
    OperationParticipant, OperationStatus, operation, operation__view, operation_participant,
    operation_participant__view,
};
use crate::access::is_verified;

pub(super) fn seed_live_roster(ctx: &ReducerContext, operation_id: u64) {
    let roster = ctx.db.operation_runtime_member();
    for signup in ctx
        .db
        .operation_participant()
        .by_operation_user()
        .filter(operation_id)
    {
        if signup.signed_off_at.is_none() && roster.member_key().find(signup.signup_key).is_none() {
            roster.insert(OperationRuntimeMember::new(
                operation_id,
                signup.user_id,
                OperationRuntimeSource::Signup,
                ctx.timestamp,
            ));
        }
    }
}

#[reducer]
fn add_operation_walk_in(
    ctx: &ReducerContext,
    operation_id: u64,
    user_id: u64,
) -> Result<(), String> {
    require_live_roster(ctx, operation_id)?;
    if !is_verified(ctx.db_read_only(), user_id) {
        return Err("walk-in must be a verified Horizon user".into());
    }
    let id = OperationParticipant::key(operation_id, user_id);
    let roster = ctx.db.operation_runtime_member();
    if let Some(member) = roster.member_key().find(id) {
        return if member.source == OperationRuntimeSource::ManualWalkIn {
            Ok(())
        } else {
            Err("user is already on the live roster".into())
        };
    }
    if ctx
        .db
        .operation_participant()
        .signup_key()
        .find(id)
        .is_some_and(|row| row.signed_off_at.is_none())
    {
        return Err("user is already on the live roster".into());
    }
    roster.insert(OperationRuntimeMember::new(
        operation_id,
        user_id,
        OperationRuntimeSource::ManualWalkIn,
        ctx.timestamp,
    ));
    Ok(())
}

#[reducer]
fn update_operation_roster_member(
    ctx: &ReducerContext,
    operation_id: u64,
    user_id: u64,
    expected_updated_at: Option<Timestamp>,
    status: OperationRuntimeStatus,
    notes: Option<String>,
) -> Result<(), String> {
    require_live_roster(ctx, operation_id)?;
    let notes = optional(notes, 5000, "runtime notes")?;
    let id = OperationParticipant::key(operation_id, user_id);
    let roster = ctx.db.operation_runtime_member();
    if let Some(row) = roster.member_key().find(id) {
        if row.status == status && row.notes == notes {
            return Ok(());
        }
        if Some(row.updated_at) != expected_updated_at {
            return Err("roster member changed; reload before editing".into());
        }
        roster.member_key().update(OperationRuntimeMember {
            status,
            notes,
            updated_at: ctx.timestamp,
            ..row
        });
    } else {
        // Older in-progress operations have no materialized signup roster.
        if !ctx
            .db
            .operation_participant()
            .signup_key()
            .find(id)
            .is_some_and(|row| row.signed_off_at.is_none())
        {
            return Err("user is not on this live roster".into());
        }
        if expected_updated_at.is_some() {
            return Err("roster member changed; reload before editing".into());
        }
        if status != OperationRuntimeStatus::NotObserved || notes.is_some() {
            roster.insert(OperationRuntimeMember {
                status,
                notes,
                ..OperationRuntimeMember::new(
                    operation_id,
                    user_id,
                    OperationRuntimeSource::Signup,
                    ctx.timestamp,
                )
            });
        }
    }
    Ok(())
}

fn require_live_roster(ctx: &ReducerContext, operation_id: u64) -> Result<(), String> {
    let db = ctx.db_read_only();
    let actor = OperationActor::resolve(db, ctx.sender()).ok_or(NOT_ACCESSIBLE)?;
    let operation = ctx
        .db
        .operation()
        .id()
        .find(operation_id)
        .filter(|row| actor.can_manage_roster(db, row.owner_squadron_id))
        .ok_or(NOT_ACCESSIBLE)?;
    if operation.status != OperationStatus::InProgress {
        return Err("live roster requires an in-progress operation".into());
    }
    Ok(())
}

#[derive(SpacetimeType)]
pub struct OperationLiveRoster {
    pub operation_id: u64,
    pub members: Vec<LiveRosterMember>,
}

#[derive(SpacetimeType)]
pub struct LiveRosterMember {
    pub user_id: u64,
    pub source: OperationRuntimeSource,
    pub status: OperationRuntimeStatus,
    pub signup: Option<LiveRosterSignup>,
    pub voice_channel_id: Option<u64>,
    pub last_confirmed_present_at: Option<Timestamp>,
    pub notes: Option<String>,
    pub updated_at: Option<Timestamp>,
}

#[derive(SpacetimeType)]
pub struct LiveRosterSignup {
    pub role_id: Option<u64>,
    pub signed_off_at: Option<Timestamp>,
}

#[view(accessor = operation_live_rosters, public)]
fn operation_live_rosters(ctx: &ViewContext) -> Vec<OperationLiveRoster> {
    let db = &ctx.db;
    let Some(actor) = OperationActor::resolve(db, ctx.sender()) else {
        return Vec::new();
    };
    let mut scopes = BTreeMap::new();
    db.operation()
        .starts_at()
        .filter(Timestamp::UNIX_EPOCH..)
        .filter(|row| {
            row.status == OperationStatus::InProgress
                && *scopes
                    .entry(row.owner_squadron_id)
                    .or_insert_with(|| actor.can_manage_roster(db, row.owner_squadron_id))
        })
        .map(|row| OperationLiveRoster {
            operation_id: row.id,
            members: project_members(db, row.id),
        })
        .collect()
}

fn project_members(db: &LocalReadOnly, operation_id: u64) -> Vec<LiveRosterMember> {
    let mut signups: BTreeMap<_, _> = db
        .operation_participant()
        .by_operation_user()
        .filter(operation_id)
        .map(|row| {
            (
                row.user_id,
                LiveRosterSignup {
                    role_id: row.role_id,
                    signed_off_at: row.signed_off_at,
                },
            )
        })
        .collect();
    let mut members: Vec<_> = db
        .operation_runtime_member()
        .by_operation_user()
        .filter(operation_id)
        .map(|row| LiveRosterMember {
            user_id: row.user_id,
            source: row.source,
            status: row.status,
            signup: signups.remove(&row.user_id),
            voice_channel_id: row.voice_channel_id,
            last_confirmed_present_at: row.last_confirmed_present_at,
            notes: row.notes,
            updated_at: Some(row.updated_at),
        })
        .collect();
    members.extend(
        signups
            .into_iter()
            .filter(|(_, row)| row.signed_off_at.is_none())
            .map(|(user_id, signup)| LiveRosterMember {
                user_id,
                source: OperationRuntimeSource::Signup,
                status: OperationRuntimeStatus::NotObserved,
                signup: Some(signup),
                voice_channel_id: None,
                last_confirmed_present_at: None,
                notes: None,
                updated_at: None,
            }),
    );
    members.sort_unstable_by_key(|row| row.user_id);
    members
}
