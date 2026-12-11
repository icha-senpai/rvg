use spacetimedb::{SpacetimeType, Timestamp, table};

mod audit;
pub(crate) mod inventory;
mod ships;
mod trades;
mod transfers;

#[derive(SpacetimeType)]
pub enum LedgerWipeKind {
    None,
    Partial,
    Full,
    Economy,
    Inventory,
    Ships,
    Reputation,
    Unknown,
}

#[table(accessor = ledger_wipe_cycle, private)]
pub struct LedgerWipeCycle {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub name: String,
    pub game_version: Option<String>,
    pub kind: LedgerWipeKind,
    pub started_at: Option<Timestamp>,
    pub ended_at: Option<Timestamp>,
    pub is_current: bool,
    pub notes: Option<String>,
    #[index(btree)]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(SpacetimeType, PartialEq, Eq)]
pub enum LedgerOwnerScope {
    Personal(u64),
    Squadron(u64),
    Treasury,
}

#[table(accessor = ledger_account, private)]
pub struct LedgerAccount {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    #[index(btree)]
    pub owner: LedgerOwnerScope,
    pub name: String,
    pub currency: String,
    pub is_default: bool,
    pub is_archived: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(SpacetimeType)]
pub enum LedgerReceiptKind {
    Income,
    Expense,
    Adjustment,
}

#[derive(SpacetimeType)]
pub enum LedgerReceiptOrigin {
    Manual,
    Transfer(u64),
    OperationSettlement(u64),
}

#[derive(SpacetimeType)]
pub struct LedgerUexReference {
    pub kind: String,
    pub external_id: u64,
}

#[table(
    accessor = ledger_receipt,
    private,
    index(accessor = by_account_cycle_time, btree(columns = [account_id, wipe_cycle_id, occurred_at]))
)]
pub struct LedgerReceipt {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub account_id: u64,
    pub wipe_cycle_id: u64,
    pub kind: LedgerReceiptKind,
    // Signed balance change in hundredths; e.g. -125 represents an expense of 1.25.
    pub amount_minor: i64,
    pub currency: String,
    pub origin: LedgerReceiptOrigin,
    #[index(btree)]
    pub reversal_of_receipt_id: Option<u64>,
    pub related_operation_id: Option<u64>,
    pub related_uex: Option<LedgerUexReference>,
    pub source_label: Option<String>,
    pub description: String,
    pub notes: Option<String>,
    pub recorded_by_user_id: Option<u64>,
    pub occurred_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
