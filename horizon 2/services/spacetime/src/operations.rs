mod after_action;
mod edits;
mod lifecycle;
mod participation;
mod reads;
mod roster;
mod runtime;
mod settlement;
mod stats;
mod templates;
mod voice;
mod workflow;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

use spacetimedb::{SpacetimeType, Timestamp, table};

#[derive(SpacetimeType, Clone, Copy, PartialEq, Eq)]
pub enum OperationStatus {
    Draft,
    Published,
    InProgress,
    Completed,
    Canceled,
}

#[derive(SpacetimeType, Clone, Copy, PartialEq, Eq)]
pub enum OperationVisibility {
    Open,
    Squadron,
    Private,
}

#[derive(SpacetimeType)]
pub enum OperationKind {
    Operation,
    SquadronTraining,
    WingTraining,
    Roleplay,
    Meeting,
    Event,
}

#[derive(SpacetimeType, Clone, Copy, PartialEq, Eq)]
pub enum OperationOutcome {
    Success,
    Failed,
}

#[table(accessor = operation, private)]
pub struct Operation {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[index(btree)]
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
    #[index(btree)]
    pub starts_at: Timestamp,
    pub ends_at: Option<Timestamp>,
    pub rsvp_deadline: Option<Timestamp>,
    pub completion_outcome: Option<OperationOutcome>,
    pub cancellation_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[default(None)]
    pub max_players: Option<u32>,
}

// These are additional audience squadrons, not owners or grants of command.
#[table(
    accessor = operation_audience_squadron,
    private,
    index(accessor = by_operation, btree(columns = [operation_id, squadron_id]))
)]
pub struct OperationAudienceSquadron {
    pub operation_id: u64,
    #[index(btree)]
    pub squadron_id: u64,
}

#[table(
    accessor = operation_role,
    private,
    index(accessor = by_operation_order, btree(columns = [operation_id, sort_order]))
)]
pub struct OperationRole {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub operation_id: u64,
    pub name: String,
    pub display_name: Option<String>,
    // None is unlimited; Some(0) is closed.
    pub capacity: Option<u32>,
    pub min_required: u32,
    pub is_required: bool,
    pub description: Option<String>,
    pub sort_order: u32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[table(
    accessor = operation_participant,
    private,
    index(accessor = by_operation_user, btree(columns = [operation_id, user_id]))
)]
pub struct OperationParticipant {
    // SpaceTimeDB has no compound unique constraint. Writers derive this key
    // from the two IDs; it must never be supplied by a client.
    #[primary_key]
    signup_key: u128,
    pub operation_id: u64,
    #[index(btree)]
    pub user_id: u64,
    pub role_id: Option<u64>,
    pub notes: Option<String>,
    pub joined_at: Timestamp,
    pub updated_at: Timestamp,
    pub signed_off_at: Option<Timestamp>,
    #[default(None)]
    pub preferred_role_ids: Option<Vec<u64>>,
}

impl OperationParticipant {
    pub fn new(
        operation_id: u64,
        user_id: u64,
        role_id: Option<u64>,
        preferred_role_ids: Option<Vec<u64>>,
        notes: Option<String>,
        joined_at: Timestamp,
    ) -> Self {
        Self {
            signup_key: Self::key(operation_id, user_id),
            operation_id,
            user_id,
            role_id,
            notes,
            joined_at,
            updated_at: joined_at,
            signed_off_at: None,
            preferred_role_ids,
        }
    }

    pub const fn key(operation_id: u64, user_id: u64) -> u128 {
        ((operation_id as u128) << u64::BITS) | (user_id as u128)
    }
}
