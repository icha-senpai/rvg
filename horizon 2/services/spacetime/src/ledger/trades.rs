use spacetimedb::{Timestamp, table};

#[table(
    accessor = ledger_trade,
    private,
    index(accessor = by_account_cycle_time, btree(columns = [account_id, wipe_cycle_id, traded_at]))
)]
pub struct LedgerTrade {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub account_id: u64,
    pub wipe_cycle_id: u64,
    pub commodity_uex_id: Option<u64>,
    pub buy_terminal_uex_id: Option<u64>,
    pub sell_terminal_uex_id: Option<u64>,
    pub quantity_1e4: u64,
    pub unit_type: String,
    pub currency: String,
    pub buy_price_per_unit_minor: i64,
    pub sell_price_per_unit_minor: i64,
    // Preserve booked results instead of recalculating from current prices.
    pub total_cost_minor: i64,
    pub total_revenue_minor: i64,
    pub profit_minor: i64,
    pub profit_per_unit_minor: i64,
    pub ship_asset_id: Option<u64>,
    pub cargo_capacity_used_1e4: Option<u64>,
    pub traded_at: Timestamp,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
