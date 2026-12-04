use spacetimedb::{SpacetimeType, Timestamp, table};

#[derive(SpacetimeType)]
pub enum PromotionBranch {
    Industries,
    Defence,
    Frontiers,
    Lifelines,
}

#[derive(SpacetimeType)]
pub struct PromotionCancellation {
    pub at: Timestamp,
    // The actor may be missing from retained historical records.
    pub by_user_id: Option<u64>,
}

#[derive(SpacetimeType)]
pub enum PromotionOfferState {
    Pending,
    Accepted(Timestamp),
    Canceled(PromotionCancellation),
    Expired(Timestamp),
}

#[table(
    accessor = promotion_offer,
    private,
    index(accessor = by_recipient_offer, btree(columns = [recipient_user_id, id]))
)]
pub struct PromotionOffer {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub recipient_user_id: u64,
    pub issued_by_user_id: u64,
    pub from_role_id: u64,
    pub to_role_id: u64,
    pub branch: Option<PromotionBranch>,
    pub state: PromotionOfferState,
    pub issued_at: Timestamp,
    #[index(btree)]
    pub expires_at: Timestamp,
}

#[table(accessor = promotion_pending_offer, private)]
pub struct PromotionPendingOffer {
    // Writers acquire the slot with issuance and release it with resolution.
    #[primary_key]
    pub recipient_user_id: u64,
    #[unique]
    pub offer_id: u64,
}
