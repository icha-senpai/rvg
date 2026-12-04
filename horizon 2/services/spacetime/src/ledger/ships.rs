use spacetimedb::{Timestamp, table};

use super::LedgerOwnerScope;

#[table(
    accessor = ledger_ship_asset,
    private,
    index(accessor = by_owner_cycle, btree(columns = [owner, wipe_cycle_id]))
)]
pub struct LedgerShipAsset {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub owner: LedgerOwnerScope,
    pub wipe_cycle_id: u64,
    pub vehicle_uex_id: Option<u64>,
    pub custom_name: Option<String>,
    pub serial_or_label: Option<String>,
    pub purchase_price_minor: Option<i64>,
    pub currency: String,
    pub acquisition_source: Option<String>,
    pub current_location: Option<String>,
    pub status: String,
    pub acquired_at: Option<Timestamp>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[table(accessor = ledger_receipt_ship, private)]
pub struct LedgerReceiptShip {
    #[primary_key]
    pub receipt_id: u64,
    #[index(btree)]
    pub ship_asset_id: u64,
}

#[table(accessor = ledger_inventory_ship, private)]
pub struct LedgerInventoryShip {
    #[primary_key]
    pub inventory_item_id: u64,
    #[index(btree)]
    pub ship_asset_id: u64,
}
