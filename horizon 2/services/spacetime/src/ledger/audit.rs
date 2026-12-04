use spacetimedb::{SpacetimeType, Timestamp, table};

use super::LedgerOwnerScope;

#[derive(SpacetimeType)]
pub enum LedgerAuditTargetKind {
    WipeCycle,
    Account,
    Receipt,
    ShipAsset,
    Trade,
    InventoryItem,
    FundTransferRequest,
    InventoryTransferRequest,
    OperationSettlement,
    Legacy(String),
}

#[derive(SpacetimeType)]
pub enum LedgerAuditCorrelation {
    FundTransfer(u64),
    InventoryTransfer(u64),
    OperationSettlement(u64),
}

#[derive(SpacetimeType)]
pub struct LedgerAuditDetails {
    pub amount_minor: Option<i64>,
    pub currency: Option<String>,
    pub quantity_1e4: Option<u64>,
    pub unit_label: Option<String>,
    pub summary: Option<String>,
}

#[table(
    accessor = ledger_audit_event,
    private,
    index(accessor = by_owner_cycle_time, btree(columns = [owner, wipe_cycle_id, recorded_at])),
    index(accessor = by_target, btree(columns = [target_kind, target_id]))
)]
pub struct LedgerAuditEvent {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub actor_user_id: Option<u64>,
    pub owner: Option<LedgerOwnerScope>,
    pub wipe_cycle_id: Option<u64>,
    pub action: String,
    pub target_kind: LedgerAuditTargetKind,
    // Historical audit entries can outlive their targets.
    pub target_id: Option<u64>,
    pub correlation: Option<LedgerAuditCorrelation>,
    pub source: Option<String>,
    pub details: Option<LedgerAuditDetails>,
    pub recorded_at: Timestamp,
}
