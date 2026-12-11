use spacetimedb::{CtxDbRead, ReducerContext, SpacetimeType, Table, ViewContext, reducer, view};

use super::builtins::AuthorityScope;
use super::policy::{
    AccessAssignmentChange, AccessChange, AccessLieutenantChange, AccessParentChange, AccessScope,
    EARLIEST, audit, can_appoint_lieutenant, has_scope, is_admin, require_admin, user_for_sender,
    verified_user,
};
use crate::command::{
    AdmiralCommand, CommandWing, GrandAdmiralCommand, SquadronWing, command_admiral,
    command_admiral__view, command_grand_admiral, command_grand_admiral__view, command_wing,
    command_wing__view, squadron_wing,
};
use crate::squadrons::{
    SquadronMembership, SquadronMembershipStatus, SquadronRole, SquadronStatus, squadron,
    squadron_membership,
};

#[derive(SpacetimeType)]
pub enum CommandLevel {
    Wing,
    Admiral,
    GrandAdmiral,
}

#[derive(SpacetimeType)]
pub struct CommandDirectoryEntry {
    pub scope: AccessScope,
    pub slug: String,
    pub name: String,
    pub parent_id: Option<u64>,
    pub assignee_user_id: Option<u64>,
}

#[view(accessor = access_command_directory, public)]
fn access_command_directory(ctx: &ViewContext) -> Vec<CommandDirectoryEntry> {
    let db = &ctx.db;
    if !is_admin(db, ctx.sender()) {
        return Vec::new();
    }
    db.command_grand_admiral()
        .created_at()
        .filter(EARLIEST..)
        .map(|row| CommandDirectoryEntry {
            scope: AccessScope::GrandAdmiral(row.id),
            slug: row.slug,
            name: row.name,
            parent_id: None,
            assignee_user_id: row.grand_admiral_user_id,
        })
        .chain(
            db.command_admiral()
                .created_at()
                .filter(EARLIEST..)
                .map(|row| CommandDirectoryEntry {
                    scope: AccessScope::Admiral(row.id),
                    slug: row.slug,
                    name: row.name,
                    parent_id: row.grand_admiral_command_id,
                    assignee_user_id: row.admiral_user_id,
                }),
        )
        .chain(
            db.command_wing()
                .created_at()
                .filter(EARLIEST..)
                .map(|row| CommandDirectoryEntry {
                    scope: AccessScope::Wing(row.id),
                    slug: row.slug,
                    name: row.name,
                    parent_id: row.admiral_command_id,
                    assignee_user_id: row.wing_commander_user_id,
                }),
        )
        .collect()
}

#[reducer]
fn create_command(
    ctx: &ReducerContext,
    level: CommandLevel,
    slug: String,
    name: String,
) -> Result<(), String> {
    require_admin(ctx)?;
    let slug = slug.trim().to_ascii_lowercase();
    let name = name.trim();
    if slug.is_empty()
        || slug.len() > 64
        || !slug.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || name.is_empty()
        || name.chars().count() > 100
    {
        return Err("invalid command slug or name".into());
    }
    let now = ctx.timestamp;
    let scope = match level {
        CommandLevel::Wing => {
            let table = ctx.db.command_wing();
            if let Some(existing) = table.slug().find(&slug) {
                return same_name(&existing.name, name);
            }
            AccessScope::Wing(
                table
                    .insert(CommandWing {
                        id: 0,
                        slug,
                        name: name.into(),
                        admiral_command_id: None,
                        wing_commander_user_id: None,
                        created_at: now,
                        updated_at: now,
                    })
                    .id,
            )
        }
        CommandLevel::Admiral => {
            let table = ctx.db.command_admiral();
            if let Some(existing) = table.slug().find(&slug) {
                return same_name(&existing.name, name);
            }
            AccessScope::Admiral(
                table
                    .insert(AdmiralCommand {
                        id: 0,
                        slug,
                        name: name.into(),
                        grand_admiral_command_id: None,
                        admiral_user_id: None,
                        created_at: now,
                        updated_at: now,
                    })
                    .id,
            )
        }
        CommandLevel::GrandAdmiral => {
            let table = ctx.db.command_grand_admiral();
            if let Some(existing) = table.slug().find(&slug) {
                return same_name(&existing.name, name);
            }
            AccessScope::GrandAdmiral(
                table
                    .insert(GrandAdmiralCommand {
                        id: 0,
                        slug,
                        name: name.into(),
                        grand_admiral_user_id: None,
                        created_at: now,
                        updated_at: now,
                    })
                    .id,
            )
        }
    };
    audit(ctx, AccessChange::CommandCreated(scope));
    Ok(())
}

fn same_name(existing: &str, requested: &str) -> Result<(), String> {
    if existing == requested {
        Ok(())
    } else {
        Err("command slug already exists with a different name".into())
    }
}

#[reducer]
fn set_command_parent(
    ctx: &ReducerContext,
    scope: AccessScope,
    parent_id: Option<u64>,
) -> Result<(), String> {
    require_admin(ctx)?;
    let previous_parent_id = match scope {
        AccessScope::Squadron(id) => {
            if ctx.db.squadron().id().find(id).is_none() {
                return Err("unknown squadron".into());
            }
            let table = ctx.db.squadron_wing();
            let existing = table.squadron_id().find(id).map(|row| row.wing_id);
            if existing == parent_id {
                return Ok(());
            }
            if let Some(wing_id) = parent_id {
                if ctx.db.command_wing().id().find(wing_id).is_none() {
                    return Err("unknown wing".into());
                }
                if existing.is_some() {
                    table.squadron_id().update(SquadronWing {
                        squadron_id: id,
                        wing_id,
                    });
                } else {
                    table.insert(SquadronWing {
                        squadron_id: id,
                        wing_id,
                    });
                }
            } else {
                table.squadron_id().delete(id);
            }
            existing
        }
        AccessScope::Wing(id) => {
            let table = ctx.db.command_wing().id();
            let row = table.find(id).ok_or("unknown wing")?;
            let previous = row.admiral_command_id;
            if previous == parent_id {
                return Ok(());
            }
            if parent_id.is_some_and(|id| ctx.db.command_admiral().id().find(id).is_none()) {
                return Err("unknown admiral command".into());
            }
            table.update(CommandWing {
                admiral_command_id: parent_id,
                updated_at: ctx.timestamp,
                ..row
            });
            previous
        }
        AccessScope::Admiral(id) => {
            let table = ctx.db.command_admiral().id();
            let row = table.find(id).ok_or("unknown admiral command")?;
            let previous = row.grand_admiral_command_id;
            if previous == parent_id {
                return Ok(());
            }
            if parent_id.is_some_and(|id| ctx.db.command_grand_admiral().id().find(id).is_none()) {
                return Err("unknown grand admiral command".into());
            }
            table.update(AdmiralCommand {
                grand_admiral_command_id: parent_id,
                updated_at: ctx.timestamp,
                ..row
            });
            previous
        }
        _ => return Err("this scope cannot have a parent".into()),
    };
    audit(
        ctx,
        AccessChange::ParentChanged(AccessParentChange {
            scope,
            previous_parent_id,
            parent_id,
        }),
    );
    Ok(())
}

#[reducer]
fn set_command_assignee(
    ctx: &ReducerContext,
    scope: AccessScope,
    user_id: Option<u64>,
) -> Result<(), String> {
    require_admin(ctx)?;
    let required = match scope {
        AccessScope::Squadron(_) => AuthorityScope::Squadron,
        AccessScope::Wing(_) => AuthorityScope::Wing,
        AccessScope::Admiral(_) => AuthorityScope::AdmiralCommand,
        AccessScope::GrandAdmiral(_) => AuthorityScope::GrandAdmiralCommand,
        _ => return Err("scope has no command seat".into()),
    };
    if user_id.is_some_and(|id| !has_scope(ctx.db_read_only(), id, required)) {
        return Err("assignee needs the matching verified command rank".into());
    }
    let previous_user_id = match scope {
        AccessScope::Squadron(id) => change_squadron_leader(ctx, id, user_id)?,
        AccessScope::Wing(id) => {
            let key = ctx.db.command_wing().id();
            let row = key.find(id).ok_or("unknown wing")?;
            let previous = row.wing_commander_user_id;
            if previous != user_id {
                key.update(CommandWing {
                    wing_commander_user_id: user_id,
                    updated_at: ctx.timestamp,
                    ..row
                });
            }
            previous
        }
        AccessScope::Admiral(id) => {
            let key = ctx.db.command_admiral().id();
            let row = key.find(id).ok_or("unknown admiral command")?;
            let previous = row.admiral_user_id;
            if previous != user_id {
                key.update(AdmiralCommand {
                    admiral_user_id: user_id,
                    updated_at: ctx.timestamp,
                    ..row
                });
            }
            previous
        }
        AccessScope::GrandAdmiral(id) => {
            let key = ctx.db.command_grand_admiral().id();
            let row = key.find(id).ok_or("unknown grand admiral command")?;
            let previous = row.grand_admiral_user_id;
            if previous != user_id {
                key.update(GrandAdmiralCommand {
                    grand_admiral_user_id: user_id,
                    updated_at: ctx.timestamp,
                    ..row
                });
            }
            previous
        }
        _ => unreachable!(),
    };
    if previous_user_id != user_id {
        audit(
            ctx,
            AccessChange::AssignmentChanged(AccessAssignmentChange {
                scope,
                previous_user_id,
                user_id,
            }),
        );
    }
    Ok(())
}

fn change_squadron_leader(
    ctx: &ReducerContext,
    squadron_id: u64,
    user_id: Option<u64>,
) -> Result<Option<u64>, String> {
    if user_id.is_some() {
        require_active_squadron(ctx, squadron_id)?;
    }
    let table = ctx.db.squadron_membership();
    let mut leaders = table.by_squadron_status_role().filter((
        squadron_id,
        SquadronMembershipStatus::Active,
        SquadronRole::Leader,
    ));
    let old = leaders.next();
    if leaders.next().is_some() {
        return Err("multiple current squadron leaders require reconciliation".into());
    }
    let previous = old.as_ref().map(|row| row.user_id);
    if previous == user_id {
        return Ok(previous);
    }
    let next = user_id
        .map(|id| active_membership(ctx, squadron_id, id))
        .transpose()?;
    if let Some(member) = old {
        write_appointment(ctx, member, SquadronRole::Member);
    }
    if let Some(member) = next {
        write_appointment(ctx, member, SquadronRole::Leader);
    }
    Ok(previous)
}

#[reducer]
fn set_squadron_lieutenant(
    ctx: &ReducerContext,
    squadron_id: u64,
    user_id: u64,
    appointed: bool,
) -> Result<(), String> {
    let db = ctx.db_read_only();
    let actor = user_for_sender(db, ctx.sender()).ok_or("access denied")?;
    if !can_appoint_lieutenant(db, actor, squadron_id) {
        return Err("access denied".into());
    }
    require_active_squadron(ctx, squadron_id)?;
    let member = active_membership(ctx, squadron_id, user_id)?;
    if member.role == SquadronRole::Leader {
        return Err("cannot change the leader appointment here".into());
    }
    let role = if appointed {
        verified_user(db, user_id)?;
        SquadronRole::Lieutenant
    } else {
        SquadronRole::Member
    };
    if member.role == role {
        return Ok(());
    }
    if appointed
        && ctx
            .db
            .squadron_membership()
            .by_squadron_status_role()
            .filter((
                squadron_id,
                SquadronMembershipStatus::Active,
                SquadronRole::Lieutenant,
            ))
            .take(2)
            .count()
            == 2
    {
        return Err("this squadron already has two active lieutenants".into());
    }
    write_appointment(ctx, member, role);
    audit(
        ctx,
        AccessChange::LieutenantChanged(AccessLieutenantChange {
            squadron_id,
            user_id,
            appointed,
        }),
    );
    Ok(())
}

fn require_active_squadron(ctx: &ReducerContext, squadron_id: u64) -> Result<(), String> {
    match ctx.db.squadron().id().find(squadron_id) {
        Some(squadron) if matches!(squadron.status, SquadronStatus::Active) => Ok(()),
        _ => Err("an active squadron is required".into()),
    }
}

fn active_membership(
    ctx: &ReducerContext,
    squadron_id: u64,
    user_id: u64,
) -> Result<SquadronMembership, String> {
    ctx.db
        .squadron_membership()
        .user_id()
        .find(user_id)
        .filter(|member| {
            member.squadron_id == squadron_id
                && matches!(member.status, SquadronMembershipStatus::Active)
        })
        .ok_or_else(|| "an active membership in this squadron is required".into())
}

fn write_appointment(ctx: &ReducerContext, member: SquadronMembership, role: SquadronRole) {
    ctx.db
        .squadron_membership()
        .user_id()
        .update(SquadronMembership {
            role,
            updated_at: ctx.timestamp,
            ..member
        });
}
