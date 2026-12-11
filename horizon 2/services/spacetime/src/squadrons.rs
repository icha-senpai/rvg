use spacetimedb::{SpacetimeType, Timestamp, table};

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

#[derive(SpacetimeType)]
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
