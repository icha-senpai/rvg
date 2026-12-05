use spacetimedb::{SpacetimeType, Timestamp, table};

#[derive(SpacetimeType)]
pub enum MemberRegion {
    Europe,
    UnitedStates,
    AsiaPacific,
}

#[derive(SpacetimeType)]
pub struct MemberExperienceRatings {
    pub space_combat: Option<u8>,
    pub ground_combat: Option<u8>,
    pub logistics_support: Option<u8>,
    pub medical: Option<u8>,
}

#[table(accessor = member_profile, private)]
pub struct MemberProfile {
    #[primary_key]
    pub user_id: u64,
    pub callsign: Option<String>,
    pub bio: Option<String>,
    pub timezone: Option<String>,
    pub region: Option<MemberRegion>,
    pub favorite_ships: Vec<String>,
    pub favorite_guns: Vec<String>,
    // These are gameplay labels, not authorization roles.
    pub primary_role: Option<String>,
    pub secondary_role: Option<String>,
    pub experience_ratings: Option<MemberExperienceRatings>,
    pub preferred_gameplay_style: Option<String>,
    pub personal_tags: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(SpacetimeType)]
pub enum MemberParticipationStatus {
    Active,
    Inactive,
    LeaveOfAbsence,
}

#[derive(SpacetimeType)]
pub struct MemberLeaveDate {
    // This is a calendar date, not a deadline at midnight UTC.
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

#[derive(SpacetimeType)]
pub enum MemberOperationCommitment {
    Full,
    Partial,
    Flexible,
}

#[derive(SpacetimeType)]
pub struct MemberNotificationSetting {
    pub key: String,
    pub enabled: bool,
}

#[table(accessor = member_preference, private)]
pub struct MemberPreference {
    #[primary_key]
    pub user_id: u64,
    pub participation_status: Option<MemberParticipationStatus>,
    // The legacy profile also has a separate free-text availability label.
    pub availability_status: Option<String>,
    pub loa_until: Option<MemberLeaveDate>,
    pub loa_note: Option<String>,
    pub preferred_times: Vec<String>,
    pub focus: Vec<String>,
    pub preferred_roles: Vec<String>,
    pub participation_roles: Vec<String>,
    pub typical_op_commitment: Option<MemberOperationCommitment>,
    pub notification_settings: Vec<MemberNotificationSetting>,
    pub site_theme: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
