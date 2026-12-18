use std::collections::{BTreeMap, BTreeSet};

use spacetimedb::{
    CtxDbRead, ReducerContext, SpacetimeType, Table, Timestamp, ViewContext, reducer, view,
};

use super::reads::OperationActor;
use super::workflow::{
    NOT_ACCESSIBLE, OperationDraftRole, choice, optional, prepare_roles, required,
    validate_audience, validate_max_players, validate_schedule,
};
use super::{
    Operation, OperationAudienceSquadron, OperationKind, OperationRole, OperationStatus,
    OperationVisibility, operation, operation__view, operation_audience_squadron,
    operation_participant, operation_role,
};

#[derive(SpacetimeType)]
pub enum DraftTextEdit {
    Set(String),
    Clear,
}

#[derive(SpacetimeType)]
pub enum DraftTimeEdit {
    Set(Timestamp),
    Clear,
}

#[derive(SpacetimeType)]
pub enum DraftCapacityEdit {
    Set(u32),
    Clear,
}

#[derive(SpacetimeType)]
pub struct DraftRoleEdit {
    pub id: Option<u64>,
    pub role: OperationDraftRole,
}

#[derive(SpacetimeType)]
pub struct OperationDraftPatch {
    pub title: Option<String>,
    pub description: Option<DraftTextEdit>,
    pub extended_description: Option<DraftTextEdit>,
    pub branch: Option<DraftTextEdit>,
    pub gameplay_type: Option<DraftTextEdit>,
    pub start_location: Option<DraftTextEdit>,
    pub operation_location: Option<DraftTextEdit>,
    pub difficulty: Option<DraftTextEdit>,
    pub strictness: Option<DraftTextEdit>,
    pub kind: Option<OperationKind>,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<DraftTimeEdit>,
    pub rsvp_deadline: Option<DraftTimeEdit>,
    pub max_players: Option<DraftCapacityEdit>,
    pub visibility: Option<OperationVisibility>,
    pub audience_squadron_ids: Option<Vec<u64>>,
    pub roles: Option<Vec<DraftRoleEdit>>,
}

#[derive(SpacetimeType)]
pub struct OperationDraftVersion {
    pub operation_id: u64,
    pub updated_at: Timestamp,
}

#[view(accessor = operation_draft_versions, public)]
fn operation_draft_versions(ctx: &ViewContext) -> Vec<OperationDraftVersion> {
    let db = &ctx.db;
    let Some(actor) = OperationActor::resolve(db, ctx.sender()) else {
        return Vec::new();
    };
    let mut scopes = BTreeMap::new();
    db.operation()
        .starts_at()
        .filter(Timestamp::UNIX_EPOCH..)
        .filter(|row| {
            row.status == OperationStatus::Draft
                && *scopes
                    .entry(row.owner_squadron_id)
                    .or_insert_with(|| actor.can_manage(db, row.owner_squadron_id))
        })
        .map(|row| OperationDraftVersion {
            operation_id: row.id,
            updated_at: row.updated_at,
        })
        .collect()
}

#[reducer]
fn edit_operation_draft(
    ctx: &ReducerContext,
    operation_id: u64,
    expected_updated_at: Timestamp,
    mut patch: OperationDraftPatch,
) -> Result<(), String> {
    let db = ctx.db_read_only();
    let actor = OperationActor::resolve(db, ctx.sender()).ok_or(NOT_ACCESSIBLE)?;
    let mut row = ctx
        .db
        .operation()
        .id()
        .find(operation_id)
        .filter(|row| actor.can_manage(db, row.owner_squadron_id))
        .ok_or(NOT_ACCESSIBLE)?;
    if row.status != OperationStatus::Draft {
        return Err("only a draft can be edited".into());
    }
    if row.updated_at != expected_updated_at {
        return Err("draft changed; reload before editing".into());
    }
    let table = ctx.db.operation_audience_squadron();
    let previous: BTreeSet<_> = table
        .by_operation()
        .filter(operation_id)
        .map(|link| link.squadron_id)
        .collect();
    let audience = patch
        .audience_squadron_ids
        .take()
        .unwrap_or_else(|| previous.iter().copied().collect());
    let visibility = patch.visibility.unwrap_or(row.visibility);
    let audience = validate_audience(db, row.owner_squadron_id, visibility, audience)?;
    apply_fields(&mut row, &mut patch)?;
    row.visibility = visibility;
    row.kind = patch.kind.unwrap_or(row.kind);
    row.starts_at = patch.starts_at.unwrap_or(row.starts_at);
    row.ends_at = patch_time(patch.ends_at, row.ends_at);
    row.rsvp_deadline = patch_time(patch.rsvp_deadline, row.rsvp_deadline);
    validate_schedule(ctx.timestamp, row.starts_at, row.ends_at, row.rsvp_deadline)?;
    if let Some(capacity) = patch.max_players {
        let limit = match capacity {
            DraftCapacityEdit::Set(limit) => Some(limit),
            DraftCapacityEdit::Clear => None,
        };
        validate_max_players(limit)?;
        if let Some(limit) = limit
            && ctx
                .db
                .operation_participant()
                .by_operation_user()
                .filter(operation_id)
                .filter(|signup| signup.signed_off_at.is_none())
                .nth(limit as usize)
                .is_some()
        {
            return Err("maximum players cannot be below its active signups".into());
        }
        row.max_players = limit;
    }
    if let Some(roles) = patch.roles {
        replace_roles(ctx, operation_id, roles)?;
    }
    for &squadron_id in previous.difference(&audience) {
        table.by_operation().delete((operation_id, squadron_id));
    }
    for &squadron_id in audience.difference(&previous) {
        table.insert(OperationAudienceSquadron {
            operation_id,
            squadron_id,
        });
    }
    row.updated_at = ctx.timestamp;
    ctx.db.operation().id().update(row);
    Ok(())
}

fn apply_fields(row: &mut Operation, patch: &mut OperationDraftPatch) -> Result<(), String> {
    if let Some(title) = patch.title.take() {
        row.title = required(title, 255, "title")?;
    }
    patch_text(&mut row.description, patch.description.take(), |v| {
        optional(v, 510, "description")
    })?;
    patch_text(
        &mut row.extended_description,
        patch.extended_description.take(),
        |v| optional(v, 5000, "extended description"),
    )?;
    patch_text(&mut row.branch, patch.branch.take(), |v| {
        choice(
            v,
            &["industries", "defence", "frontiers", "lifelines"],
            "branch",
        )
    })?;
    patch_text(&mut row.gameplay_type, patch.gameplay_type.take(), |v| {
        optional(v, 255, "gameplay type")
    })?;
    patch_text(&mut row.start_location, patch.start_location.take(), |v| {
        optional(v, 2000, "start location")
    })?;
    patch_text(
        &mut row.operation_location,
        patch.operation_location.take(),
        |v| optional(v, 2000, "operation location"),
    )?;
    patch_text(&mut row.difficulty, patch.difficulty.take(), |v| {
        choice(v, &["low", "medium", "high"], "difficulty")
    })?;
    patch_text(&mut row.strictness, patch.strictness.take(), |v| {
        choice(v, &["casual", "normal", "strict", "roleplay"], "strictness")
    })
}

fn replace_roles(
    ctx: &ReducerContext,
    operation_id: u64,
    inputs: Vec<DraftRoleEdit>,
) -> Result<(), String> {
    let table = ctx.db.operation_role();
    let mut previous: BTreeMap<_, _> = table
        .by_operation_order()
        .filter(operation_id)
        .map(|role| (role.id, role))
        .collect();
    let (ids, roles): (Vec<_>, Vec<_>) = inputs
        .into_iter()
        .map(|input| (input.id, input.role))
        .unzip();
    let roles = prepare_roles(roles, ctx.timestamp)?;
    // Drafts normally have no participants, but an earlier schema or import may
    // already contain signups. Do not discard their assignments or history.
    let mut referenced: BTreeMap<u64, u64> = BTreeMap::new();
    for row in ctx
        .db
        .operation_participant()
        .by_operation_user()
        .filter(operation_id)
    {
        if let Some(id) = row.role_id {
            *referenced.entry(id).or_default() += u64::from(row.signed_off_at.is_none());
        }
        for id in row.preferred_role_ids.into_iter().flatten() {
            referenced.entry(id).or_default();
        }
    }
    let replacement = ids
        .into_iter()
        .zip(roles)
        .map(|(id, role)| {
            if let Some(id) = id {
                let old = previous
                    .remove(&id)
                    .ok_or("role must belong to this draft and appear once")?;
                if role.capacity.is_some_and(|capacity| {
                    u64::from(capacity) < *referenced.get(&id).unwrap_or(&0)
                }) {
                    return Err("role capacity cannot be below its active signups");
                }
                Ok(OperationRole {
                    id,
                    operation_id,
                    created_at: old.created_at,
                    ..role
                })
            } else {
                Ok(OperationRole {
                    operation_id,
                    ..role
                })
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    if previous.keys().any(|id| referenced.contains_key(id)) {
        return Err("cannot remove a role linked to a signup".into());
    }
    for id in previous.into_keys() {
        table.id().delete(id);
    }
    for role in replacement {
        if role.id == 0 {
            table.insert(role);
        } else {
            table.id().update(role);
        }
    }
    Ok(())
}

fn patch_time(edit: Option<DraftTimeEdit>, current: Option<Timestamp>) -> Option<Timestamp> {
    match edit {
        None => current,
        Some(DraftTimeEdit::Clear) => None,
        Some(DraftTimeEdit::Set(value)) => Some(value),
    }
}

fn patch_text(
    target: &mut Option<String>,
    edit: Option<DraftTextEdit>,
    parse: impl FnOnce(Option<String>) -> Result<Option<String>, String>,
) -> Result<(), String> {
    match edit {
        None => {}
        Some(DraftTextEdit::Clear) => *target = None,
        Some(DraftTextEdit::Set(value)) => *target = parse(Some(value))?,
    }
    Ok(())
}
