use spacetimedb::{SpacetimeType, Timestamp, table};

use super::LedgerOwnerScope;

#[derive(SpacetimeType, PartialEq, Eq)]
pub enum LedgerInventorySource {
    Item(u64),
    Component(u64),
    Commodity(u64),
    Custom,
}

#[table(
    accessor = ledger_inventory_item,
    private,
    index(accessor = by_owner_cycle, btree(columns = [owner, wipe_cycle_id]))
)]
pub struct LedgerInventoryItem {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub owner: LedgerOwnerScope,
    pub wipe_cycle_id: u64,
    pub source: LedgerInventorySource,
    pub custom_name: Option<String>,
    pub category: Option<String>,
    // Fixed-point quantity in ten-thousandths of unit_label, not currency.
    pub quantity_1e4: u64,
    pub unit_label: Option<String>,
    pub location_name: Option<String>,
    pub terminal_uex_id: Option<u64>,
    pub purchase_price_minor: Option<i64>,
    pub estimated_value_minor: Option<i64>,
    pub currency: String,
    pub status: String,
    pub related_operation_id: Option<u64>,
    pub operation_settlement_id: Option<u64>,
    pub last_inventory_transfer_id: Option<u64>,
    pub transfer_origin_item_id: Option<u64>,
    pub provenance_locked: bool,
    pub acquired_at: Option<Timestamp>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
