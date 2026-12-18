mod commands;
mod policy;

pub(crate) use policy::{
    MyAccess, OPERATION_CREATE, OPERATION_MEMBERS_MANAGE, OPERATION_VIEW, SQUADRON_MEMBERS_MANAGE,
    SQUADRON_VIEW, access_for_sender, is_verified,
};

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) use policy::{bootstrap_test_director, grant_test_role};

use spacetimedb::{Timestamp, table};

pub mod builtins {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum AuthorityScope {
        Member,
        Squadron,
        Wing,
        AdmiralCommand,
        GrandAdmiralCommand,
        Organization,
    }

    pub struct BuiltinRole {
        pub slug: &'static str,
        pub name: &'static str,
        pub scope: AuthorityScope,
    }

    const fn role(slug: &'static str, name: &'static str, scope: AuthorityScope) -> BuiltinRole {
        BuiltinRole { slug, name, scope }
    }

    use AuthorityScope::*;

    pub const MEMBER: BuiltinRole = role("member", "Member", Member);
    pub const CIT: BuiltinRole = role("cit", "Commander in Training", Squadron);
    pub const COMMANDER: BuiltinRole = role("commander", "Commander", Squadron);
    pub const WING_COMMANDER: BuiltinRole = role("wing_commander", "Wing Commander", Wing);
    pub const ADMIRAL: BuiltinRole = role("admiral", "Admiral", AdmiralCommand);
    pub const GRAND_ADMIRAL: BuiltinRole =
        role("grand_admiral", "Grand Admiral", GrandAdmiralCommand);
    pub const DIRECTOR: BuiltinRole = role("director", "Director", Organization);
    pub const TECH_DIRECTOR: BuiltinRole =
        role("tech_director", "Technical Director", Organization);

    pub const ALL: [BuiltinRole; 8] = [
        MEMBER,
        CIT,
        COMMANDER,
        WING_COMMANDER,
        ADMIRAL,
        GRAND_ADMIRAL,
        DIRECTOR,
        TECH_DIRECTOR,
    ];
}

#[table(accessor = access_role, private)]
pub struct AccessRole {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[table(accessor = access_permission, private)]
pub struct AccessPermission {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

// SpaceTimeDB deduplicates identical rows. Keep grant metadata in audit records
// so that each link table contains only the two IDs that define the grant.
#[table(
    accessor = access_user_role,
    private,
    index(accessor = by_user_role, btree(columns = [user_id, role_id]))
)]
pub struct AccessUserRole {
    pub user_id: u64,
    #[index(btree)]
    pub role_id: u64,
}

#[table(
    accessor = access_role_permission,
    private,
    index(accessor = by_role_permission, btree(columns = [role_id, permission_id]))
)]
pub struct AccessRolePermission {
    pub role_id: u64,
    #[index(btree)]
    pub permission_id: u64,
}
