use std::collections::{BTreeMap, BTreeSet};

use spacetimedb::{
    CtxDbRead, LocalReadOnly, ReducerContext, SpacetimeType, Table, Timestamp, ViewContext,
    reducer, table, view,
};

use super::reads::OperationActor;
use super::roster::{has_active_signup, require_live_roster};
use super::runtime::{
    OperationRuntimeMember, OperationRuntimeSource, OperationVoiceChannel,
    operation_runtime_member, operation_voice_channel, operation_voice_channel__view,
};
use super::workflow::{NOT_ACCESSIBLE, required};
use super::{OperationParticipant, OperationStatus, operation, operation__view};

#[table(accessor = operation_voice_layout, private)]
pub struct OperationVoiceLayout {
    #[primary_key]
    pub operation_id: u64,
    pub revision: u64,
}

#[derive(SpacetimeType)]
pub struct VoiceChannelInput {
    pub id: Option<u64>,
    pub name: String,
}

#[reducer]
fn save_operation_voice_layout(
    ctx: &ReducerContext,
    operation_id: u64,
    expected_revision: u64,
    channels: Vec<VoiceChannelInput>,
) -> Result<(), String> {
    let db = ctx.db_read_only();
    let actor = OperationActor::resolve(db, ctx.sender()).ok_or(NOT_ACCESSIBLE)?;
    let operation = ctx
        .db
        .operation()
        .id()
        .find(operation_id)
        .filter(|row| actor.can_manage_roster(db, row.owner_squadron_id))
        .ok_or(NOT_ACCESSIBLE)?;
    if !editable(operation.status) {
        return Err("voice layout is locked for terminal operations".into());
    }
    let version = ctx
        .db
        .operation_voice_layout()
        .operation_id()
        .find(operation_id);
    let current_revision = version.as_ref().map_or(0, |row| row.revision);
    let table = ctx.db.operation_voice_channel();
    let mut remaining: BTreeMap<_, _> = table
        .by_operation_order()
        .filter(operation_id)
        .map(|row| (row.id, row))
        .collect();
    let mut seen = BTreeSet::new();
    let mut updates = Vec::new();
    let mut inserts = Vec::new();
    for (position, input) in channels.into_iter().enumerate() {
        let name = required(input.name, 100, "voice channel name")?;
        let sort_order = u32::try_from(position).map_err(|_| "too many voice channels")?;
        if let Some(id) = input.id {
            if !seen.insert(id) {
                return Err("voice channel may appear only once".into());
            }
            let row = remaining
                .remove(&id)
                .ok_or("voice channel does not belong to this operation")?;
            if row.name != name || row.sort_order != sort_order {
                updates.push(OperationVoiceChannel {
                    name,
                    sort_order,
                    updated_at: ctx.timestamp,
                    ..row
                });
            }
        } else {
            inserts.push(OperationVoiceChannel {
                id: 0,
                operation_id,
                name,
                sort_order,
                discord_channel_id: None,
                created_at: ctx.timestamp,
                updated_at: ctx.timestamp,
            });
        }
    }
    if remaining.is_empty() && updates.is_empty() && inserts.is_empty() {
        return Ok(());
    }
    if current_revision != expected_revision {
        return Err("voice layout changed; reload before editing".into());
    }
    if remaining
        .values()
        .any(|row| row.discord_channel_id.is_some())
    {
        return Err("a Discord-linked channel cannot be removed from the layout".into());
    }
    let revision = current_revision
        .checked_add(1)
        .ok_or("voice layout revision exhausted")?;
    if !remaining.is_empty() {
        let roster = ctx.db.operation_runtime_member();
        for member in roster.by_operation_user().filter(operation_id) {
            if member
                .voice_channel_id
                .is_some_and(|id| remaining.contains_key(&id))
            {
                roster.member_key().update(OperationRuntimeMember {
                    voice_channel_id: None,
                    updated_at: ctx.timestamp,
                    ..member
                });
            }
        }
    }
    for id in remaining.into_keys() {
        table.id().delete(id);
    }
    for row in updates {
        table.id().update(row);
    }
    for row in inserts {
        table.insert(row);
    }
    let revision_row = OperationVoiceLayout {
        operation_id,
        revision,
    };
    let revisions = ctx.db.operation_voice_layout();
    if version.is_some() {
        revisions.operation_id().update(revision_row);
    } else {
        revisions.insert(revision_row);
    }
    Ok(())
}

#[reducer]
fn assign_operation_voice_channel(
    ctx: &ReducerContext,
    operation_id: u64,
    user_id: u64,
    expected_updated_at: Option<Timestamp>,
    channel_id: Option<u64>,
) -> Result<(), String> {
    require_live_roster(ctx, operation_id)?;
    if let Some(id) = channel_id
        && !ctx
            .db
            .operation_voice_channel()
            .id()
            .find(id)
            .is_some_and(|row| row.operation_id == operation_id)
    {
        return Err("voice channel does not belong to this operation".into());
    }
    let key = OperationParticipant::key(operation_id, user_id);
    let roster = ctx.db.operation_runtime_member();
    if let Some(row) = roster.member_key().find(key) {
        if row.voice_channel_id == channel_id {
            return Ok(());
        }
        if Some(row.updated_at) != expected_updated_at {
            return Err("roster member changed; reload before editing".into());
        }
        roster.member_key().update(OperationRuntimeMember {
            voice_channel_id: channel_id,
            updated_at: ctx.timestamp,
            ..row
        });
    } else {
        if !has_active_signup(ctx, key) {
            return Err("user is not on this live roster".into());
        }
        if channel_id.is_none() {
            return Ok(());
        }
        if expected_updated_at.is_some() {
            return Err("roster member changed; reload before editing".into());
        }
        roster.insert(OperationRuntimeMember {
            voice_channel_id: channel_id,
            ..OperationRuntimeMember::new(
                operation_id,
                user_id,
                OperationRuntimeSource::Signup,
                ctx.timestamp,
            )
        });
    }
    Ok(())
}

#[derive(SpacetimeType)]
pub struct VisibleVoiceChannel {
    pub id: u64,
    pub name: String,
    pub provisioned: bool,
}

#[derive(SpacetimeType)]
pub struct VisibleOperationVoiceLayout {
    pub operation_id: u64,
    pub revision: u64,
    pub channels: Vec<VisibleVoiceChannel>,
}

#[view(accessor = operation_voice_layouts, public)]
fn operation_voice_layouts(ctx: &ViewContext) -> Vec<VisibleOperationVoiceLayout> {
    let db = &ctx.db;
    let Some(actor) = OperationActor::resolve(db, ctx.sender()) else {
        return Vec::new();
    };
    let mut scopes = BTreeMap::new();
    db.operation()
        .starts_at()
        .filter(Timestamp::UNIX_EPOCH..)
        .filter(|row| {
            editable(row.status)
                && *scopes
                    .entry(row.owner_squadron_id)
                    .or_insert_with(|| actor.can_manage_roster(db, row.owner_squadron_id))
        })
        .map(|row| VisibleOperationVoiceLayout {
            operation_id: row.id,
            revision: db
                .operation_voice_layout()
                .operation_id()
                .find(row.id)
                .map_or(0, |r| r.revision),
            channels: project_channels(db, row.id),
        })
        .collect()
}

fn project_channels(db: &LocalReadOnly, operation_id: u64) -> Vec<VisibleVoiceChannel> {
    let mut rows: Vec<_> = db
        .operation_voice_channel()
        .by_operation_order()
        .filter(operation_id)
        .collect();
    rows.sort_unstable_by_key(|row| (row.sort_order, row.id));
    rows.into_iter()
        .map(|row| VisibleVoiceChannel {
            id: row.id,
            name: row.name,
            provisioned: row.discord_channel_id.is_some(),
        })
        .collect()
}

fn editable(status: OperationStatus) -> bool {
    matches!(
        status,
        OperationStatus::Draft | OperationStatus::Published | OperationStatus::InProgress
    )
}
