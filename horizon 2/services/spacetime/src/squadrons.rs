use spacetimedb::{
    CtxDbRead, LocalReadOnly, ReducerContext, SpacetimeType, Table, Timestamp, ViewContext,
    reducer, table, view,
};

use crate::access::{
    MyAccess, SQUADRON_MEMBERS_MANAGE, SQUADRON_VIEW, access_for_sender, is_verified,
};
use crate::users::citizen_identity__view;

#[derive(SpacetimeType)]
pub enum SquadronStatus {
    Active,
    Inactive,
    Disbanded,
}

#[table(accessor = squadron, private)]
pub struct Squadron {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub slug: String,
    #[unique]
    pub name: String,
    #[index(btree)]
    pub status: SquadronStatus,
    pub branch: Option<String>,
    pub division: Option<String>,
    pub motto: Option<String>,
    pub description: Option<String>,
    pub primary_color: Option<String>,
    pub secondary_color: Option<String>,
    pub recruiting: bool,
    pub recruitment_message: Option<String>,
    pub discord_channel_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(SpacetimeType, Clone, Copy, PartialEq, Eq)]
pub enum SquadronMembershipStatus {
    Pending,
    Active,
    Banned,
}

#[derive(SpacetimeType, Clone, Copy, PartialEq, Eq)]
pub enum SquadronRole {
    Member,
    Lieutenant,
    Leader,
}

#[table(
    accessor = squadron_membership,
    private,
    index(accessor = by_squadron_status_role, btree(columns = [squadron_id, status, role]))
)]
pub struct SquadronMembership {
    // One current membership or application per Horizon user, including bans.
    #[primary_key]
    pub user_id: u64,
    pub squadron_id: u64,
    pub status: SquadronMembershipStatus,
    pub role: SquadronRole,
    pub joined_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(SpacetimeType)]
pub struct SquadronMembershipVersion {
    pub status: SquadronMembershipStatus,
    pub updated_at: Timestamp,
}

#[derive(SpacetimeType)]
pub struct SquadronDirectoryEntry {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub branch: Option<String>,
    pub recruiting: bool,
    pub can_manage_members: bool,
}

#[derive(SpacetimeType)]
pub struct VisibleSquadronMembership {
    pub user_id: u64,
    pub squadron_id: u64,
    pub display_name: Option<String>,
    pub role: SquadronRole,
    pub created_at: Timestamp,
    pub joined_at: Option<Timestamp>,
    pub version: SquadronMembershipVersion,
}

const NOT_ACCESSIBLE: &str = "squadron is not accessible";

fn can_manage_members(db: &LocalReadOnly, access: &MyAccess, squadron_id: u64) -> bool {
    access.permits_in_command(db, Some(squadron_id), SQUADRON_MEMBERS_MANAGE)
}

fn active_squadron(db: &LocalReadOnly, squadron_id: u64) -> Result<Squadron, String> {
    db.squadron()
        .id()
        .find(squadron_id)
        .filter(|row| matches!(row.status, SquadronStatus::Active))
        .ok_or_else(|| NOT_ACCESSIBLE.into())
}

fn require_membership_manager(ctx: &ReducerContext, squadron_id: u64) -> Result<MyAccess, String> {
    let db = ctx.db_read_only();
    let access = access_for_sender(db, ctx.sender())
        .filter(|access| can_manage_members(db, access, squadron_id))
        .ok_or(NOT_ACCESSIBLE)?;
    active_squadron(db, squadron_id)?;
    Ok(access)
}

fn current_membership(
    db: &LocalReadOnly,
    squadron_id: u64,
    user_id: u64,
    expected: SquadronMembershipVersion,
) -> Result<SquadronMembership, String> {
    let membership = db
        .squadron_membership()
        .user_id()
        .find(user_id)
        .filter(|row| row.squadron_id == squadron_id)
        .ok_or("squadron membership is not available")?;
    if membership.status != expected.status || membership.updated_at != expected.updated_at {
        return Err("squadron membership changed; reload before retrying".into());
    }
    Ok(membership)
}

#[reducer]
pub(crate) fn apply_to_squadron(ctx: &ReducerContext, squadron_id: u64) -> Result<(), String> {
    let db = ctx.db_read_only();
    let access = access_for_sender(db, ctx.sender())
        .filter(|access| access.has_member_permission(SQUADRON_VIEW))
        .ok_or(NOT_ACCESSIBLE)?;
    let squadron = active_squadron(db, squadron_id)?;
    let table = ctx.db.squadron_membership();
    if let Some(row) = table.user_id().find(access.user_id) {
        if row.squadron_id == squadron_id && row.status == SquadronMembershipStatus::Pending {
            return Ok(());
        }
        return Err("you already have a squadron membership or application".into());
    }
    if !squadron.recruiting {
        return Err("this squadron is not accepting applications".into());
    }
    table.insert(SquadronMembership {
        user_id: access.user_id,
        squadron_id,
        status: SquadronMembershipStatus::Pending,
        role: SquadronRole::Member,
        joined_at: None,
        created_at: ctx.timestamp,
        updated_at: ctx.timestamp,
    });
    Ok(())
}

#[reducer]
pub(crate) fn approve_squadron_application(
    ctx: &ReducerContext,
    squadron_id: u64,
    user_id: u64,
    expected: SquadronMembershipVersion,
) -> Result<(), String> {
    let actor = require_membership_manager(ctx, squadron_id)?;
    if actor.user_id == user_id {
        return Err("you cannot approve your own application".into());
    }
    let db = ctx.db_read_only();
    let row = current_membership(db, squadron_id, user_id, expected)?;
    if row.status != SquadronMembershipStatus::Pending {
        return Err("a pending squadron application is required".into());
    }
    if !is_verified(db, user_id) {
        return Err("the applicant must still be verified".into());
    }
    ctx.db
        .squadron_membership()
        .user_id()
        .update(SquadronMembership {
            status: SquadronMembershipStatus::Active,
            role: SquadronRole::Member,
            joined_at: Some(ctx.timestamp),
            updated_at: ctx.timestamp,
            ..row
        });
    Ok(())
}

#[reducer]
pub(crate) fn remove_squadron_membership(
    ctx: &ReducerContext,
    squadron_id: u64,
    user_id: u64,
    expected: SquadronMembershipVersion,
) -> Result<(), String> {
    let actor = require_membership_manager(ctx, squadron_id)?;
    if actor.user_id == user_id {
        return Err("use leave_squadron to end your own membership".into());
    }
    end_membership(ctx, squadron_id, user_id, expected)
}

#[reducer]
pub(crate) fn leave_squadron(
    ctx: &ReducerContext,
    squadron_id: u64,
    expected: SquadronMembershipVersion,
) -> Result<(), String> {
    // A recognized user can withdraw or leave even if recruiting is closed,
    // the squadron is inactive, or the user has lost verified access.
    let access = access_for_sender(ctx.db_read_only(), ctx.sender()).ok_or(NOT_ACCESSIBLE)?;
    end_membership(ctx, squadron_id, access.user_id, expected)
}

fn end_membership(
    ctx: &ReducerContext,
    squadron_id: u64,
    user_id: u64,
    expected: SquadronMembershipVersion,
) -> Result<(), String> {
    let row = current_membership(ctx.db_read_only(), squadron_id, user_id, expected)?;
    if row.status == SquadronMembershipStatus::Banned {
        return Err("a squadron ban cannot be removed by ending a membership".into());
    }
    if row.role == SquadronRole::Leader {
        return Err("change the leader appointment before ending this membership".into());
    }
    ctx.db.squadron_membership().user_id().delete(user_id);
    Ok(())
}

#[view(accessor = visible_squadrons, public, primary_key = id)]
pub(crate) fn visible_squadrons(ctx: &ViewContext) -> Vec<SquadronDirectoryEntry> {
    let db = &ctx.db;
    let Some(access) = access_for_sender(db, ctx.sender()).filter(|access| access.verified) else {
        return vec![];
    };
    let can_browse = access.has_member_permission(SQUADRON_VIEW);
    db.squadron()
        .status()
        .filter(SquadronStatus::Active)
        .filter_map(|row| {
            let can_manage_members = can_manage_members(db, &access, row.id);
            (can_browse || can_manage_members || access.squadron_id == Some(row.id)).then_some(
                SquadronDirectoryEntry {
                    id: row.id,
                    slug: row.slug,
                    name: row.name,
                    branch: row.branch,
                    recruiting: row.recruiting,
                    can_manage_members,
                },
            )
        })
        .collect()
}

#[view(accessor = my_squadron_membership, public)]
pub(crate) fn my_squadron_membership(ctx: &ViewContext) -> Option<VisibleSquadronMembership> {
    let db = &ctx.db;
    let access = access_for_sender(db, ctx.sender())?;
    db.squadron_membership()
        .user_id()
        .find(access.user_id)
        .map(|row| project_membership(db, row))
}

#[view(accessor = managed_squadron_memberships, public, primary_key = user_id)]
pub(crate) fn managed_squadron_memberships(ctx: &ViewContext) -> Vec<VisibleSquadronMembership> {
    let db = &ctx.db;
    let Some(access) = access_for_sender(db, ctx.sender()).filter(|access| access.verified) else {
        return vec![];
    };
    db.squadron()
        .status()
        .filter(SquadronStatus::Active)
        .filter(|row| can_manage_members(db, &access, row.id))
        .flat_map(|squadron| {
            db.squadron_membership()
                .by_squadron_status_role()
                .filter(squadron.id)
                .map(|row| project_membership(db, row))
        })
        .collect()
}

fn project_membership(db: &LocalReadOnly, row: SquadronMembership) -> VisibleSquadronMembership {
    VisibleSquadronMembership {
        user_id: row.user_id,
        squadron_id: row.squadron_id,
        display_name: db
            .citizen_identity()
            .horizon_user_id()
            .find(row.user_id)
            .and_then(|user| user.display_name.or(user.preferred_username)),
        role: row.role,
        created_at: row.created_at,
        joined_at: row.joined_at,
        version: SquadronMembershipVersion {
            status: row.status,
            updated_at: row.updated_at,
        },
    }
}
