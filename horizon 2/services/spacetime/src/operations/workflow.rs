use std::collections::BTreeSet;

use spacetimedb::{
    CtxDbRead, LocalReadOnly, ReducerContext, SpacetimeType, Table, Timestamp, reducer, table,
};

use super::reads::{OperationActor, active_squadron};
use super::{
    Operation, OperationAudienceSquadron, OperationKind, OperationRole, OperationStatus,
    OperationVisibility, operation, operation_audience_squadron, operation_role,
};

pub(super) const NOT_ACCESSIBLE: &str = "operation is not accessible";

#[table(accessor = operation_draft_request, private)]
pub struct OperationDraftRequest {
    // The caller chooses a nonce; the reducer scopes it to the creator.
    #[primary_key]
    pub request_key: u128,
    pub request_id: u64,
    #[unique]
    pub operation_id: u64,
}

#[derive(SpacetimeType)]
pub struct OperationDraftInput {
    pub owner_squadron_id: Option<u64>,
    pub visibility: OperationVisibility,
    pub audience_squadron_ids: Vec<u64>,
    pub kind: OperationKind,
    pub title: String,
    pub description: Option<String>,
    pub extended_description: Option<String>,
    pub branch: Option<String>,
    pub gameplay_type: Option<String>,
    pub start_location: Option<String>,
    pub operation_location: Option<String>,
    pub difficulty: Option<String>,
    pub strictness: Option<String>,
    pub starts_at: Timestamp,
    pub ends_at: Option<Timestamp>,
    pub rsvp_deadline: Option<Timestamp>,
    pub max_players: Option<u32>,
    pub roles: Vec<OperationDraftRole>,
}

#[derive(SpacetimeType)]
pub struct OperationDraftRole {
    pub name: String,
    pub display_name: Option<String>,
    pub capacity: Option<u32>,
    pub min_required: u32,
    pub is_required: bool,
    pub description: Option<String>,
}

#[reducer]
pub(super) fn create_operation_draft(
    ctx: &ReducerContext,
    request_id: u64,
    input: OperationDraftInput,
) -> Result<(), String> {
    let db = ctx.db_read_only();
    let actor = OperationActor::resolve(db, ctx.sender()).ok_or(NOT_ACCESSIBLE)?;
    let request_key = (u128::from(actor.user_id()) << u64::BITS) | u128::from(request_id);
    if let Some(request) = ctx
        .db
        .operation_draft_request()
        .request_key()
        .find(request_key)
    {
        let original = ctx
            .db
            .operation()
            .id()
            .find(request.operation_id)
            .ok_or(NOT_ACCESSIBLE)?;
        return if actor.can_manage(db, original.owner_squadron_id) {
            Ok(())
        } else {
            Err(NOT_ACCESSIBLE.into())
        };
    }
    if !actor.can_manage(db, input.owner_squadron_id) {
        return Err(NOT_ACCESSIBLE.into());
    }
    let extra = validate_audience(
        db,
        input.owner_squadron_id,
        input.visibility,
        input.audience_squadron_ids,
    )?;
    validate_schedule(
        ctx.timestamp,
        input.starts_at,
        input.ends_at,
        input.rsvp_deadline,
    )?;
    validate_max_players(input.max_players)?;
    let operation = Operation {
        id: 0,
        creator_user_id: actor.user_id(),
        owner_squadron_id: input.owner_squadron_id,
        visibility: input.visibility,
        status: OperationStatus::Draft,
        kind: input.kind,
        title: required(input.title, 255, "title")?,
        description: optional(input.description, 510, "description")?,
        extended_description: optional(input.extended_description, 5000, "extended description")?,
        branch: choice(
            input.branch,
            &["industries", "defence", "frontiers", "lifelines"],
            "branch",
        )?,
        gameplay_type: optional(input.gameplay_type, 255, "gameplay type")?,
        start_location: optional(input.start_location, 2000, "start location")?,
        operation_location: optional(input.operation_location, 2000, "operation location")?,
        difficulty: choice(input.difficulty, &["low", "medium", "high"], "difficulty")?,
        strictness: choice(
            input.strictness,
            &["casual", "normal", "strict", "roleplay"],
            "strictness",
        )?,
        starts_at: input.starts_at,
        ends_at: input.ends_at,
        rsvp_deadline: input.rsvp_deadline,
        completion_outcome: None,
        cancellation_reason: None,
        created_at: ctx.timestamp,
        updated_at: ctx.timestamp,
        max_players: input.max_players,
    };
    let roles = prepare_roles(input.roles, ctx.timestamp)?;
    let operation = ctx.db.operation().insert(operation);
    for role in roles {
        ctx.db.operation_role().insert(OperationRole {
            operation_id: operation.id,
            ..role
        });
    }
    for squadron_id in extra {
        ctx.db
            .operation_audience_squadron()
            .insert(OperationAudienceSquadron {
                operation_id: operation.id,
                squadron_id,
            });
    }
    ctx.db
        .operation_draft_request()
        .insert(OperationDraftRequest {
            request_key,
            request_id,
            operation_id: operation.id,
        });
    Ok(())
}

#[reducer]
pub(super) fn publish_operation(ctx: &ReducerContext, operation_id: u64) -> Result<(), String> {
    let db = ctx.db_read_only();
    let actor = OperationActor::resolve(db, ctx.sender()).ok_or(NOT_ACCESSIBLE)?;
    let operation = ctx
        .db
        .operation()
        .id()
        .find(operation_id)
        .filter(|row| actor.can_manage(db, row.owner_squadron_id))
        .ok_or(NOT_ACCESSIBLE)?;
    match operation.status {
        OperationStatus::Published => return Ok(()),
        OperationStatus::Draft => {}
        _ => return Err("only a draft can be published".into()),
    }
    if operation.starts_at <= ctx.timestamp {
        return Err("cannot publish an operation whose start time has passed".into());
    }
    let extra = ctx
        .db
        .operation_audience_squadron()
        .by_operation()
        .filter(operation_id)
        .map(|row| row.squadron_id)
        .collect();
    validate_audience(db, operation.owner_squadron_id, operation.visibility, extra)?;
    ctx.db.operation().id().update(Operation {
        status: OperationStatus::Published,
        updated_at: ctx.timestamp,
        ..operation
    });
    Ok(())
}

pub(super) fn validate_max_players(max_players: Option<u32>) -> Result<(), String> {
    if max_players == Some(0) {
        return Err("maximum players must be at least one".into());
    }
    Ok(())
}

pub(super) fn validate_schedule(
    now: Timestamp,
    starts_at: Timestamp,
    ends_at: Option<Timestamp>,
    rsvp_deadline: Option<Timestamp>,
) -> Result<(), String> {
    if starts_at <= now {
        return Err("start time must be in the future".into());
    }
    if ends_at.is_some_and(|end| end <= starts_at) {
        return Err("end time must be after start time".into());
    }
    if rsvp_deadline.is_some_and(|deadline| deadline >= starts_at) {
        return Err("RSVP deadline must be before start time".into());
    }
    Ok(())
}

pub(super) fn validate_audience(
    db: &LocalReadOnly,
    owner: Option<u64>,
    visibility: OperationVisibility,
    extra: Vec<u64>,
) -> Result<BTreeSet<u64>, String> {
    if owner.is_some_and(|id| !active_squadron(db, id)) {
        return Err("owning squadron must be active".into());
    }
    if visibility != OperationVisibility::Squadron && !extra.is_empty() {
        return Err("only squadron visibility accepts additional audience squadrons".into());
    }
    if visibility == OperationVisibility::Squadron && owner.is_none() && extra.is_empty() {
        return Err("squadron visibility needs an owning or audience squadron".into());
    }
    let extra: BTreeSet<_> = extra.into_iter().filter(|id| Some(*id) != owner).collect();
    if extra.iter().any(|id| !active_squadron(db, *id)) {
        return Err("all audience squadrons must be active".into());
    }
    Ok(extra)
}

pub(super) fn prepare_roles(
    roles: Vec<OperationDraftRole>,
    now: Timestamp,
) -> Result<Vec<OperationRole>, String> {
    let mut used = BTreeSet::new();
    roles
        .into_iter()
        .enumerate()
        .map(|(position, role)| {
            let name = required(role.name, 255, "role name")?;
            if !used.insert(name.to_lowercase()) {
                return Err("operation role names must be distinct".into());
            }
            if role
                .capacity
                .is_some_and(|capacity| role.min_required > capacity)
            {
                return Err("role minimum exceeds its capacity".into());
            }
            Ok(OperationRole {
                id: 0,
                operation_id: 0,
                name,
                display_name: optional(role.display_name, 255, "role display name")?,
                capacity: role.capacity,
                min_required: role.min_required,
                is_required: role.is_required,
                description: optional(role.description, 5000, "role description")?,
                sort_order: u32::try_from(position).map_err(|_| "too many operation roles")?,
                created_at: now,
                updated_at: now,
            })
        })
        .collect()
}

pub(super) fn required(value: String, max: usize, field: &str) -> Result<String, String> {
    optional(Some(value), max, field)?.ok_or_else(|| format!("{field} is required"))
}

pub(super) fn optional(
    value: Option<String>,
    max: usize,
    field: &str,
) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.chars().count() > max {
        return Err(format!("{field} exceeds {max} characters"));
    }
    Ok((!value.is_empty()).then(|| value.to_owned()))
}

pub(super) fn choice(
    value: Option<String>,
    allowed: &[&str],
    field: &str,
) -> Result<Option<String>, String> {
    let value = optional(value, 32, field)?;
    if value
        .as_deref()
        .is_some_and(|value| !allowed.contains(&value))
    {
        return Err(format!("invalid {field}"));
    }
    Ok(value)
}
