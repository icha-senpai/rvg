use spacetimedb::{Timestamp, table};

#[table(accessor = command_grand_admiral, private)]
pub struct GrandAdmiralCommand {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub slug: String,
    pub name: String,
    pub grand_admiral_user_id: Option<u64>,
    #[index(btree)]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[table(accessor = command_admiral, private)]
pub struct AdmiralCommand {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub slug: String,
    pub name: String,
    pub grand_admiral_command_id: Option<u64>,
    pub admiral_user_id: Option<u64>,
    #[index(btree)]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[table(accessor = command_wing, private)]
pub struct CommandWing {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[unique]
    pub slug: String,
    pub name: String,
    pub admiral_command_id: Option<u64>,
    pub wing_commander_user_id: Option<u64>,
    #[index(btree)]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[table(accessor = squadron_wing, private)]
pub struct SquadronWing {
    #[primary_key]
    pub squadron_id: u64,
    #[index(btree)]
    pub wing_id: u64,
}
