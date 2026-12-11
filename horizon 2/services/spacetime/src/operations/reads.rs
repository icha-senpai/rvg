use std::collections::BTreeMap;

use spacetimedb::{Identity, LocalReadOnly, SpacetimeType, Timestamp, ViewContext, view};

use super::workflow::operation_draft_request__view;
use super::{
    Operation, OperationKind, OperationParticipant, OperationStatus, OperationVisibility,
    operation__view, operation_audience_squadron__view, operation_participant__view,
    operation_role__view,
};
use crate::access::{
    AccessScope, MyAccess, OPERATION_CREATE, OPERATION_MEMBERS_MANAGE, OPERATION_VIEW,
    access_for_sender,
};
use crate::command::{command_admiral__view, command_wing__view, squadron_wing__view};
use crate::squadrons::{SquadronStatus, squadron__view};

pub(super) struct OperationActor(MyAccess);

impl OperationActor {
    pub(super) fn resolve(db: &LocalReadOnly, sender: Identity) -> Option<Self> {
        access_for_sender(db, sender)
            .filter(|access| access.verified)
            .map(Self)
    }

    pub(super) fn user_id(&self) -> u64 {
        self.0.user_id
    }

    pub(super) fn can_manage(&self, db: &LocalReadOnly, owner_squadron_id: Option<u64>) -> bool {
        self.permitted_in_command(db, owner_squadron_id, OPERATION_CREATE)
    }

    pub(super) fn can_manage_roster(
        &self,
        db: &LocalReadOnly,
        owner_squadron_id: Option<u64>,
    ) -> bool {
        self.permitted_in_command(db, owner_squadron_id, OPERATION_MEMBERS_MANAGE)
    }

    fn permitted_in_command(
        &self,
        db: &LocalReadOnly,
        owner_squadron_id: Option<u64>,
        slug: &str,
    ) -> bool {
        let mut scopes = self.0.permissions.iter().filter(|p| p.slug == slug);
        if scopes.clone().any(|p| p.scope == AccessScope::Organization) {
            return true;
        }
        let Some(id) = owner_squadron_id.filter(|id| active_squadron(db, *id)) else {
            return false;
        };
        let wing = db
            .squadron_wing()
            .squadron_id()
            .find(id)
            .and_then(|link| db.command_wing().id().find(link.wing_id));
        let admiral = wing
            .as_ref()
            .and_then(|row| row.admiral_command_id)
            .and_then(|parent| db.command_admiral().id().find(parent));
        scopes.any(|permission| match permission.scope {
            AccessScope::Squadron(squadron) => squadron == id,
            AccessScope::Wing(command) => wing.as_ref().is_some_and(|row| row.id == command),
            AccessScope::Admiral(command) => admiral.as_ref().is_some_and(|row| row.id == command),
            AccessScope::GrandAdmiral(command) => admiral
                .as_ref()
                .is_some_and(|row| row.grand_admiral_command_id == Some(command)),
            _ => false,
        })
    }

    // Management access may expose a draft or restricted operation, but does not make
    // the caller eligible to sign up outside the published audience.
    pub(super) fn in_audience(&self, db: &LocalReadOnly, operation: &Operation) -> bool {
        if !self.0.permissions.iter().any(|permission| {
            permission.slug == OPERATION_VIEW
                && matches!(
                    permission.scope,
                    AccessScope::Member | AccessScope::Organization
                )
        }) {
            return false;
        }
        match operation.visibility {
            OperationVisibility::Open => true,
            OperationVisibility::Private => operation.creator_user_id == self.user_id(),
            OperationVisibility::Squadron => self.0.squadron_id.is_some_and(|id| {
                operation.owner_squadron_id == Some(id)
                    || db
                        .operation_audience_squadron()
                        .by_operation()
                        .filter((operation.id, id))
                        .next()
                        .is_some()
            }),
        }
    }
}

pub(super) fn active_squadron(db: &LocalReadOnly, id: u64) -> bool {
    db.squadron()
        .id()
        .find(id)
        .is_some_and(|row| matches!(row.status, SquadronStatus::Active))
}

#[derive(SpacetimeType)]
pub struct VisibleOperation {
    pub id: u64,
    pub draft_request_id: Option<u64>,
    pub creator_user_id: u64,
    pub owner_squadron_id: Option<u64>,
    pub visibility: OperationVisibility,
    pub status: OperationStatus,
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
    pub can_manage: bool,
    pub in_signup_audience: bool,
    pub audience_squadron_ids: Option<Vec<u64>>,
    pub roles: Vec<VisibleOperationRole>,
    pub active_signup_count: u64,
    pub my_signup: Option<OwnOperationSignup>,
}

#[derive(SpacetimeType)]
pub struct VisibleOperationRole {
    pub id: u64,
    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub capacity: Option<u32>,
    pub min_required: u32,
    pub is_required: bool,
    pub sort_order: u32,
    pub filled: u64,
}

#[derive(SpacetimeType)]
pub struct OwnOperationSignup {
    pub role_id: Option<u64>,
    pub notes: Option<String>,
    pub joined_at: Timestamp,
    pub signed_off_at: Option<Timestamp>,
}

#[view(accessor = visible_operations, public)]
fn visible_operations(ctx: &ViewContext) -> Vec<VisibleOperation> {
    let db = &ctx.db;
    let Some(actor) = OperationActor::resolve(db, ctx.sender()) else {
        return Vec::new();
    };
    let mut manager_by_owner = BTreeMap::new();
    db.operation()
        .starts_at()
        .filter(Timestamp::UNIX_EPOCH..)
        .filter_map(|operation| {
            if !matches!(
                operation.status,
                OperationStatus::Draft | OperationStatus::Published | OperationStatus::InProgress
            ) {
                return None;
            }
            let can_manage = *manager_by_owner
                .entry(operation.owner_squadron_id)
                .or_insert_with(|| actor.can_manage(db, operation.owner_squadron_id));
            let in_audience =
                operation.status != OperationStatus::Draft && actor.in_audience(db, &operation);
            (can_manage || in_audience)
                .then(|| project(db, &actor, operation, can_manage, in_audience))
        })
        .collect()
}

fn project(
    db: &LocalReadOnly,
    actor: &OperationActor,
    operation: Operation,
    can_manage: bool,
    in_signup_audience: bool,
) -> VisibleOperation {
    let id = operation.id;
    let mut filled = BTreeMap::new();
    let mut active_signup_count = 0;
    for signup in db.operation_participant().by_operation_user().filter(id) {
        if signup.signed_off_at.is_none() {
            active_signup_count += 1;
            if let Some(role_id) = signup.role_id {
                *filled.entry(role_id).or_insert(0) += 1;
            }
        }
    }
    let roles = db
        .operation_role()
        .by_operation_order()
        .filter(id)
        .map(|role| VisibleOperationRole {
            id: role.id,
            name: role.name,
            display_name: role.display_name,
            description: role.description,
            capacity: role.capacity,
            min_required: role.min_required,
            is_required: role.is_required,
            sort_order: role.sort_order,
            filled: filled.get(&role.id).copied().unwrap_or_default(),
        })
        .collect();
    let my_signup = db
        .operation_participant()
        .signup_key()
        .find(OperationParticipant::key(id, actor.user_id()))
        .map(|row| OwnOperationSignup {
            role_id: row.role_id,
            notes: row.notes,
            joined_at: row.joined_at,
            signed_off_at: row.signed_off_at,
        });
    let audience_squadron_ids = can_manage.then(|| {
        db.operation_audience_squadron()
            .by_operation()
            .filter(id)
            .map(|row| row.squadron_id)
            .collect()
    });
    let draft_request_id = (operation.creator_user_id == actor.user_id())
        .then(|| db.operation_draft_request().operation_id().find(id))
        .flatten()
        .map(|row| row.request_id);

    VisibleOperation {
        id,
        draft_request_id,
        creator_user_id: operation.creator_user_id,
        owner_squadron_id: operation.owner_squadron_id,
        visibility: operation.visibility,
        status: operation.status,
        kind: operation.kind,
        title: operation.title,
        description: operation.description,
        extended_description: operation.extended_description,
        branch: operation.branch,
        gameplay_type: operation.gameplay_type,
        start_location: operation.start_location,
        operation_location: operation.operation_location,
        difficulty: operation.difficulty,
        strictness: operation.strictness,
        starts_at: operation.starts_at,
        ends_at: operation.ends_at,
        rsvp_deadline: operation.rsvp_deadline,
        can_manage,
        in_signup_audience,
        audience_squadron_ids,
        roles,
        active_signup_count,
        my_signup,
    }
}
