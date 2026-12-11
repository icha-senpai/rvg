use super::OperationParticipant;
use spacetimedb::{SpacetimeType, Timestamp, table};

#[table(
    accessor = operation_voice_channel,
    private,
    index(accessor = by_operation_order, btree(columns = [operation_id, sort_order]))
)]
pub struct OperationVoiceChannel {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub operation_id: u64,
    pub name: String,
    pub sort_order: u32,
    // A layout can be saved before its Discord channel is provisioned.
    pub discord_channel_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(SpacetimeType, Clone, Copy, PartialEq, Eq)]
pub enum OperationRuntimeSource {
    Signup,
    DiscordWalkIn,
    ManualWalkIn,
}

#[derive(SpacetimeType, Clone, Copy, PartialEq, Eq)]
pub enum OperationRuntimeStatus {
    Active,
    NotObserved,
    Excused,
    Finished,
    TechnicalIssue,
}

#[table(
    accessor = operation_runtime_member,
    private,
    index(accessor = by_operation_user, btree(columns = [operation_id, user_id]))
)]
pub struct OperationRuntimeMember {
    #[primary_key]
    pub(in crate::operations) member_key: u128,
    pub operation_id: u64,
    #[index(btree)]
    pub user_id: u64,
    pub source: OperationRuntimeSource,
    pub status: OperationRuntimeStatus,
    // Desired internal layout channel, not an observed Discord voice location.
    pub voice_channel_id: Option<u64>,
    pub last_confirmed_present_at: Option<Timestamp>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl OperationRuntimeMember {
    pub fn new(
        operation_id: u64,
        user_id: u64,
        source: OperationRuntimeSource,
        now: Timestamp,
    ) -> Self {
        Self {
            member_key: OperationParticipant::key(operation_id, user_id),
            operation_id,
            user_id,
            source,
            status: match source {
                OperationRuntimeSource::Signup => OperationRuntimeStatus::NotObserved,
                _ => OperationRuntimeStatus::Active,
            },
            voice_channel_id: None,
            last_confirmed_present_at: None,
            notes: None,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(SpacetimeType)]
pub enum OperationPresenceKind {
    Present,
    NotObserved,
    // Present in Discord and discovered as a walk-in during this sync.
    WalkIn,
}

#[derive(SpacetimeType)]
pub struct OperationPresenceObservation {
    pub user_id: u64,
    pub kind: OperationPresenceKind,
}

#[table(
    accessor = operation_presence_sync,
    private,
    index(accessor = by_operation_time, btree(columns = [operation_id, synced_at]))
)]
pub struct OperationPresenceSync {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub operation_id: u64,
    pub synced_by_user_id: Option<u64>,
    pub synced_at: Timestamp,
    pub source_discord_channel_ids: Vec<u64>,
    pub observations: Vec<OperationPresenceObservation>,
}
