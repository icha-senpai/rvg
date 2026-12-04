use spacetimedb::{Identity, SpacetimeType, Timestamp, table};

#[derive(SpacetimeType)]
pub struct DiscordVoiceChannelProvision {
    pub voice_channel_id: u64,
    pub discord_guild_id: u64,
}

#[derive(SpacetimeType)]
pub enum DiscordJobEffect {
    UpsertAnnouncement(u64),
    RemoveAnnouncement(u64),
    ProvisionVoiceChannel(DiscordVoiceChannelProvision),
    // Keep the resolved Discord ID so cleanup can outlive its layout row.
    RemoveVoiceChannel(u64),
}

#[derive(SpacetimeType)]
pub enum DiscordJobStatus {
    Pending,
    Processing,
    Completed,
    Failed,
    NeedsReconciliation,
    Superseded,
}

#[table(
    accessor = discord_job,
    private,
    index(accessor = by_status_available, btree(columns = [status, available_at]))
)]
pub struct DiscordJob {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    // Derived by the enqueue reducer from the originating mutation and this effect's target.
    #[unique]
    pub idempotency_key: String,
    #[index(btree)]
    pub operation_id: u64,
    pub effect: DiscordJobEffect,
    pub status: DiscordJobStatus,
    // Increment on claim; an acknowledgement must match this attempt and the claimant.
    pub attempts: u32,
    pub available_at: Timestamp,
    pub claimed_by: Option<Identity>,
    pub lease_expires_at: Option<Timestamp>,
    pub last_attempt_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub last_error_code: Option<String>,
    pub created_at: Timestamp,
}

#[table(
    accessor = discord_announcement_delivery,
    private,
    index(accessor = by_operation_channel, btree(columns = [operation_id, discord_channel_id]))
)]
pub struct DiscordAnnouncementDelivery {
    #[primary_key]
    delivery_key: u128,
    pub operation_id: u64,
    pub discord_channel_id: u64,
    pub discord_message_id: u64,
    pub delivered_at: Timestamp,
    pub removed_at: Option<Timestamp>,
    // Imported message mappings may not have a Horizon 2 job.
    pub last_applied_job_id: Option<u64>,
}

impl DiscordAnnouncementDelivery {
    #[allow(dead_code)]
    pub fn new(
        operation_id: u64,
        discord_channel_id: u64,
        discord_message_id: u64,
        delivered_at: Timestamp,
    ) -> Self {
        Self {
            delivery_key: ((operation_id as u128) << u64::BITS) | (discord_channel_id as u128),
            operation_id,
            discord_channel_id,
            discord_message_id,
            delivered_at,
            removed_at: None,
            last_applied_job_id: None,
        }
    }
}
