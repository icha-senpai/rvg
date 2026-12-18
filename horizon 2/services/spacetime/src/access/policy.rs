use std::collections::BTreeSet;

use spacetimedb::{
    CtxDbRead, Identity, LocalReadOnly, ReducerContext, ScheduleAt, SpacetimeType, Table,
    Timestamp, ViewContext, reducer, table, view,
};

use super::builtins::{self, AuthorityScope, BuiltinRole};
use super::{
    AccessPermission, AccessRole, AccessRolePermission, AccessUserRole, access_permission,
    access_permission__view, access_role, access_role__view, access_role_permission,
    access_role_permission__view, access_user_role, access_user_role__view,
};
use crate::command::{
    command_admiral__view, command_grand_admiral__view, command_wing__view, squadron_wing__view,
};
use crate::squadrons::{
    SquadronMembershipStatus, SquadronRole, SquadronStatus, squadron__view,
    squadron_membership__view,
};
use crate::users::{citizen_identity__view, horizon_user__view};

pub(super) const LIEUTENANT_MANAGE: &str = "squadron.lieutenant.manage";
pub(crate) const OPERATION_CREATE: &str = "operation.create";
pub(crate) const OPERATION_VIEW: &str = "operation.view";
pub(crate) const OPERATION_MEMBERS_MANAGE: &str = "operation.members.manage";
pub(crate) const SQUADRON_VIEW: &str = "squadron.view";
pub(crate) const SQUADRON_MEMBERS_MANAGE: &str = "squadron.members.manage";
pub(super) const EARLIEST: Timestamp = Timestamp::UNIX_EPOCH;

const PERMISSIONS: [(&str, &str); 7] = [
    (
        "access.manage",
        "Manage role grants and command assignments",
    ),
    (
        OPERATION_VIEW,
        "Read operations within the authorized audience",
    ),
    (
        OPERATION_CREATE,
        "Create operations in the assigned command",
    ),
    (
        OPERATION_MEMBERS_MANAGE,
        "Manage operation participants in the assigned command",
    ),
    (SQUADRON_VIEW, "Read authorized squadron information"),
    (
        SQUADRON_MEMBERS_MANAGE,
        "Manage members in the assigned command",
    ),
    (LIEUTENANT_MANAGE, "Appoint and remove squadron lieutenants"),
];

#[derive(SpacetimeType, Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AccessScope {
    Member,
    Squadron(u64),
    Wing(u64),
    Admiral(u64),
    GrandAdmiral(u64),
    Organization,
}

#[derive(SpacetimeType)]
pub struct ScopedPermission {
    pub slug: String,
    pub scope: AccessScope,
}

#[derive(SpacetimeType)]
pub struct MyAccess {
    pub user_id: u64,
    pub verified: bool,
    pub roles: Vec<String>,
    pub squadron_id: Option<u64>,
    pub squadron_appointment: Option<SquadronRole>,
    pub permissions: Vec<ScopedPermission>,
}

impl MyAccess {
    pub(crate) fn has_member_permission(&self, slug: &str) -> bool {
        self.verified
            && self.permissions.iter().any(|permission| {
                permission.slug == slug
                    && matches!(
                        permission.scope,
                        AccessScope::Member | AccessScope::Organization
                    )
            })
    }

    pub(crate) fn permits_in_command(
        &self,
        db: &LocalReadOnly,
        squadron_id: Option<u64>,
        slug: &str,
    ) -> bool {
        if !self.verified {
            return false;
        }
        let mut scopes = self
            .permissions
            .iter()
            .filter(|p| p.slug == slug)
            .peekable();
        if scopes.peek().is_none() {
            return false;
        }
        if scopes.clone().any(|p| p.scope == AccessScope::Organization) {
            return true;
        }
        let Some(id) = squadron_id.filter(|id| {
            db.squadron()
                .id()
                .find(*id)
                .is_some_and(|row| matches!(row.status, SquadronStatus::Active))
        }) else {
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
            AccessScope::Squadron(scope) => scope == id,
            AccessScope::Wing(scope) => wing.as_ref().is_some_and(|row| row.id == scope),
            AccessScope::Admiral(scope) => admiral.as_ref().is_some_and(|row| row.id == scope),
            AccessScope::GrandAdmiral(scope) => admiral
                .as_ref()
                .is_some_and(|row| row.grand_admiral_command_id == Some(scope)),
            _ => false,
        })
    }
}

#[derive(SpacetimeType)]
pub enum AccessChange {
    RoleGrant(AccessRoleChange),
    CommandCreated(AccessScope),
    AssignmentChanged(AccessAssignmentChange),
    ParentChanged(AccessParentChange),
    LieutenantChanged(AccessLieutenantChange),
}

#[derive(SpacetimeType)]
pub struct AccessRoleChange {
    pub user_id: u64,
    pub role_id: u64,
    pub granted: bool,
}

#[derive(SpacetimeType)]
pub struct AccessAssignmentChange {
    pub scope: AccessScope,
    pub previous_user_id: Option<u64>,
    pub user_id: Option<u64>,
}

#[derive(SpacetimeType)]
pub struct AccessParentChange {
    pub scope: AccessScope,
    pub previous_parent_id: Option<u64>,
    pub parent_id: Option<u64>,
}

#[derive(SpacetimeType)]
pub struct AccessLieutenantChange {
    pub squadron_id: u64,
    pub user_id: u64,
    pub appointed: bool,
}

#[table(accessor = access_audit, private)]
pub struct AccessAudit {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub actor: Identity,
    pub change: AccessChange,
    pub at: Timestamp,
}

pub(super) fn audit(ctx: &ReducerContext, change: AccessChange) {
    ctx.db.access_audit().insert(AccessAudit {
        id: 0,
        actor: ctx.sender(),
        change,
        at: ctx.timestamp,
    });
}

#[derive(SpacetimeType)]
pub enum BootstrapAdminRole {
    Director,
    TechnicalDirector,
}

// In 2.17 the host makes scheduled reducers callable by the database owner
// only. No rows are scheduled; this is an explicit operator command.
#[table(accessor = access_bootstrap_request, private, scheduled(bootstrap_access))]
pub struct AccessBootstrapRequest {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub scheduled_at: ScheduleAt,
    pub user_id: u64,
    pub role: BootstrapAdminRole,
}

#[reducer]
fn bootstrap_access(ctx: &ReducerContext, request: AccessBootstrapRequest) -> Result<(), String> {
    if ctx.sender_auth().is_internal() {
        return Err("bootstrap must be invoked by the database owner".into());
    }
    verified_user(ctx.db_read_only(), request.user_id)?;
    seed_catalog(ctx)?;
    let slug = match request.role {
        BootstrapAdminRole::Director => builtins::DIRECTOR.slug,
        BootstrapAdminRole::TechnicalDirector => builtins::TECH_DIRECTOR.slug,
    };
    let role = ctx.db.access_role().slug().find(slug.to_owned()).unwrap();
    if ctx
        .db
        .access_user_role()
        .by_user_role()
        .filter((request.user_id, role.id))
        .next()
        .is_some()
    {
        return Ok(());
    }
    if has_other_admin(ctx.db_read_only(), None) {
        return Err("an active administrator already exists".into());
    }
    write_grant(ctx, request.user_id, role.id, true);
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn bootstrap_test_director(ctx: &ReducerContext, user_id: u64) -> Result<(), String> {
    bootstrap_access(
        ctx,
        AccessBootstrapRequest {
            id: 0,
            scheduled_at: ScheduleAt::Time(ctx.timestamp),
            user_id,
            role: BootstrapAdminRole::Director,
        },
    )
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn grant_test_role(
    ctx: &ReducerContext,
    user_id: u64,
    role: &builtins::BuiltinRole,
) -> Result<(), String> {
    set_access_role(ctx, user_id, role.slug.into(), true)
}

fn seed_catalog(ctx: &ReducerContext) -> Result<(), String> {
    for (slug, name) in PERMISSIONS {
        if ctx
            .db
            .access_permission()
            .slug()
            .find(slug.to_owned())
            .is_none()
        {
            ctx.db.access_permission().insert(AccessPermission {
                id: 0,
                slug: slug.into(),
                name: name.into(),
                description: None,
                created_at: ctx.timestamp,
                updated_at: ctx.timestamp,
            });
        }
    }
    for builtin in builtins::ALL {
        let role = match ctx.db.access_role().slug().find(builtin.slug.to_owned()) {
            Some(role) if role.is_system => role,
            Some(_) => return Err(format!("non-system role conflicts with {}", builtin.slug)),
            None => ctx.db.access_role().insert(AccessRole {
                id: 0,
                slug: builtin.slug.into(),
                name: builtin.name.into(),
                description: None,
                is_system: true,
                created_at: ctx.timestamp,
                updated_at: ctx.timestamp,
            }),
        };
        for (slug, _) in PERMISSIONS {
            let include = match builtin.scope {
                AuthorityScope::Organization => true,
                AuthorityScope::Member => matches!(slug, OPERATION_VIEW | SQUADRON_VIEW),
                AuthorityScope::Squadron => matches!(
                    slug,
                    OPERATION_CREATE
                        | OPERATION_MEMBERS_MANAGE
                        | SQUADRON_MEMBERS_MANAGE
                        | LIEUTENANT_MANAGE
                ),
                _ => matches!(
                    slug,
                    OPERATION_CREATE | OPERATION_MEMBERS_MANAGE | SQUADRON_MEMBERS_MANAGE
                ),
            };
            if include {
                let permission_id = ctx
                    .db
                    .access_permission()
                    .slug()
                    .find(slug.to_owned())
                    .unwrap()
                    .id;
                ctx.db
                    .access_role_permission()
                    .insert(AccessRolePermission {
                        role_id: role.id,
                        permission_id,
                    });
            }
        }
    }
    Ok(())
}

#[reducer]
fn set_access_role(
    ctx: &ReducerContext,
    user_id: u64,
    role_slug: String,
    granted: bool,
) -> Result<(), String> {
    require_admin(ctx)?;
    let db = ctx.db_read_only();
    if granted {
        verified_user(db, user_id)?;
    } else if db.horizon_user().id().find(user_id).is_none() {
        return Err("unknown user".into());
    }
    let slug = role_slug.trim().to_ascii_lowercase();
    let builtin = builtins::ALL
        .into_iter()
        .find(|role| role.slug == slug)
        .ok_or("unknown built-in role")?;
    let role = db
        .access_role()
        .slug()
        .find(slug)
        .filter(|r| r.is_system)
        .ok_or("role catalog is not initialized")?;
    let exists = db
        .access_user_role()
        .by_user_role()
        .filter((user_id, role.id))
        .next()
        .is_some();
    if exists == granted {
        return Ok(());
    }
    if !granted
        && builtin.scope == AuthorityScope::Organization
        && !has_other_admin(db, Some((user_id, role.id)))
    {
        return Err("cannot remove the last active administrator".into());
    }
    write_grant(ctx, user_id, role.id, granted);
    Ok(())
}

fn write_grant(ctx: &ReducerContext, user_id: u64, role_id: u64, granted: bool) {
    let table = ctx.db.access_user_role();
    if granted {
        table.insert(AccessUserRole { user_id, role_id });
    } else {
        table.by_user_role().delete((user_id, role_id));
    }
    audit(
        ctx,
        AccessChange::RoleGrant(AccessRoleChange {
            user_id,
            role_id,
            granted,
        }),
    );
}

pub(crate) fn is_verified(db: &LocalReadOnly, user_id: u64) -> bool {
    db.horizon_user().id().find(user_id).is_some()
        && db
            .citizen_identity()
            .horizon_user_id()
            .find(user_id)
            .is_some_and(|identity| identity.rsi_verified)
}

pub(super) fn verified_user(db: &LocalReadOnly, user_id: u64) -> Result<(), String> {
    if is_verified(db, user_id) {
        Ok(())
    } else {
        Err("a verified Horizon user is required".into())
    }
}

pub(super) fn user_for_sender(db: &LocalReadOnly, sender: Identity) -> Option<u64> {
    let user_id = db
        .citizen_identity()
        .auth_identity()
        .find(sender)?
        .horizon_user_id;
    db.horizon_user().id().find(user_id).map(|user| user.id)
}

fn grants(db: &LocalReadOnly, user_id: u64) -> impl Iterator<Item = (u64, BuiltinRole)> + '_ {
    db.access_user_role()
        .by_user_role()
        .filter(user_id)
        .filter_map(move |grant| {
            let role = db
                .access_role()
                .id()
                .find(grant.role_id)
                .filter(|r| r.is_system)?;
            builtins::ALL
                .into_iter()
                .find(|builtin| builtin.slug == role.slug)
                .map(|builtin| (role.id, builtin))
        })
}

pub(super) fn has_scope(db: &LocalReadOnly, user_id: u64, scope: AuthorityScope) -> bool {
    is_verified(db, user_id) && grants(db, user_id).any(|(_, role)| role.scope == scope)
}

fn has_other_admin(db: &LocalReadOnly, excluded: Option<(u64, u64)>) -> bool {
    [builtins::DIRECTOR, builtins::TECH_DIRECTOR]
        .into_iter()
        .any(|builtin| {
            db.access_role()
                .slug()
                .find(builtin.slug.to_owned())
                .filter(|role| role.is_system)
                .is_some_and(|role| {
                    db.access_user_role()
                        .role_id()
                        .filter(role.id)
                        .any(|grant| {
                            Some((grant.user_id, role.id)) != excluded
                                && is_verified(db, grant.user_id)
                        })
                })
        })
}

pub(super) fn require_admin(ctx: &ReducerContext) -> Result<(), String> {
    if is_admin(ctx.db_read_only(), ctx.sender()) {
        Ok(())
    } else {
        Err("access denied".into())
    }
}

pub(super) fn is_admin(db: &LocalReadOnly, sender: Identity) -> bool {
    user_for_sender(db, sender).is_some_and(|id| has_scope(db, id, AuthorityScope::Organization))
}

fn resolve_access(db: &LocalReadOnly, user_id: u64, verified: bool) -> MyAccess {
    let roles: Vec<_> = grants(db, user_id).collect();
    let appointment = db
        .squadron_membership()
        .user_id()
        .find(user_id)
        .filter(|member| {
            matches!(member.status, SquadronMembershipStatus::Active)
                && db
                    .squadron()
                    .id()
                    .find(member.squadron_id)
                    .is_some_and(|s| matches!(s.status, SquadronStatus::Active))
        });
    let mut permissions = BTreeSet::new();
    if verified {
        for (id, role) in &roles {
            let scopes: Vec<_> = match role.scope {
                AuthorityScope::Member => vec![AccessScope::Member],
                AuthorityScope::Organization => vec![AccessScope::Organization],
                AuthorityScope::Squadron => appointment
                    .as_ref()
                    .filter(|member| member.role == SquadronRole::Leader)
                    .map(|member| AccessScope::Squadron(member.squadron_id))
                    .into_iter()
                    .collect(),
                AuthorityScope::Wing => db
                    .command_wing()
                    .created_at()
                    .filter(EARLIEST..)
                    .filter(|row| row.wing_commander_user_id == Some(user_id))
                    .map(|row| AccessScope::Wing(row.id))
                    .collect(),
                AuthorityScope::AdmiralCommand => db
                    .command_admiral()
                    .created_at()
                    .filter(EARLIEST..)
                    .filter(|row| row.admiral_user_id == Some(user_id))
                    .map(|row| AccessScope::Admiral(row.id))
                    .collect(),
                AuthorityScope::GrandAdmiralCommand => db
                    .command_grand_admiral()
                    .created_at()
                    .filter(EARLIEST..)
                    .filter(|row| row.grand_admiral_user_id == Some(user_id))
                    .map(|row| AccessScope::GrandAdmiral(row.id))
                    .collect(),
            };
            if scopes.is_empty() {
                continue;
            }
            let slugs: Vec<_> = if role.scope == AuthorityScope::Organization {
                PERMISSIONS
                    .iter()
                    .map(|(slug, _)| (*slug).to_owned())
                    .collect()
            } else {
                db.access_role_permission()
                    .by_role_permission()
                    .filter(*id)
                    .filter_map(|grant| db.access_permission().id().find(grant.permission_id))
                    .map(|permission| permission.slug)
                    .collect()
            };
            for slug in slugs {
                for scope in &scopes {
                    permissions.insert((slug.clone(), *scope));
                }
            }
        }
        if let Some(member) = appointment
            .as_ref()
            .filter(|member| member.role == SquadronRole::Lieutenant)
        {
            for slug in [
                OPERATION_CREATE,
                OPERATION_MEMBERS_MANAGE,
                SQUADRON_MEMBERS_MANAGE,
            ] {
                permissions.insert((slug.into(), AccessScope::Squadron(member.squadron_id)));
            }
        }
    }
    let mut roles: Vec<_> = roles
        .into_iter()
        .map(|(_, role)| role.slug.to_string())
        .collect();
    roles.sort_unstable();
    MyAccess {
        user_id,
        verified,
        roles,
        squadron_id: appointment.as_ref().map(|row| row.squadron_id),
        squadron_appointment: appointment.map(|row| row.role),
        permissions: permissions
            .into_iter()
            .map(|(slug, scope)| ScopedPermission { slug, scope })
            .collect(),
    }
}

pub(super) fn can_appoint_lieutenant(db: &LocalReadOnly, user_id: u64, squadron_id: u64) -> bool {
    resolve_access(db, user_id, is_verified(db, user_id))
        .permissions
        .into_iter()
        .any(|permission| {
            permission.slug == LIEUTENANT_MANAGE
                && (permission.scope == AccessScope::Organization
                    || permission.scope == AccessScope::Squadron(squadron_id))
        })
}

#[view(accessor = my_access, public)]
fn my_access(ctx: &ViewContext) -> Option<MyAccess> {
    access_for_sender(&ctx.db, ctx.sender())
}

pub(crate) fn access_for_sender(db: &LocalReadOnly, sender: Identity) -> Option<MyAccess> {
    let user_id = user_for_sender(db, sender)?;
    Some(resolve_access(db, user_id, is_verified(db, user_id)))
}
