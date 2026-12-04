use spacetimedb::{Timestamp, table};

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
