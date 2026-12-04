use spacetimedb::{SpacetimeType, Timestamp, table};

use super::LedgerOwnerScope;

#[derive(SpacetimeType)]
pub enum LedgerTransferDestination {
    Account(u64),
    External,
}

#[derive(SpacetimeType)]
pub struct LedgerTransferReceiptPair {
    pub source_receipt_id: u64,
    // External transfers have no destination-side receipt.
    pub destination_receipt_id: Option<u64>,
}

#[derive(SpacetimeType)]
pub struct LedgerTransferPosting {
    pub approved_by_user_id: Option<u64>,
    pub approved_at: Timestamp,
    pub completed_at: Timestamp,
    pub receipts: LedgerTransferReceiptPair,
}

#[derive(SpacetimeType)]
pub struct LedgerTransferRejection {
    pub rejected_by_user_id: Option<u64>,
    pub rejected_at: Timestamp,
    pub reason: Option<String>,
}

#[derive(SpacetimeType)]
pub struct LedgerTransferReversal {
    pub posting: LedgerTransferPosting,
    pub reversed_by_user_id: Option<u64>,
    pub reversed_at: Timestamp,
    pub notes: Option<String>,
    pub receipts: LedgerTransferReceiptPair,
}

#[derive(SpacetimeType)]
pub enum LedgerTransferState {
    Pending,
    Rejected(LedgerTransferRejection),
    Completed(LedgerTransferPosting),
    Reversed(LedgerTransferReversal),
}

#[table(
    accessor = ledger_fund_transfer_request,
    private,
    index(accessor = by_source_cycle, btree(columns = [source_account_id, wipe_cycle_id])),
    index(accessor = by_destination_cycle, btree(columns = [destination, wipe_cycle_id]))
)]
pub struct LedgerFundTransferRequest {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub requested_by_user_id: u64,
    pub source_account_id: u64,
    pub destination: LedgerTransferDestination,
    pub wipe_cycle_id: u64,
    // The requested magnitude in hundredths; the receipts carry the signs.
    pub amount_minor: u64,
    pub currency: String,
    pub description: String,
    pub notes: Option<String>,
    pub requested_at: Timestamp,
    pub occurred_at: Timestamp,
    pub state: LedgerTransferState,
}

#[derive(SpacetimeType)]
pub enum LedgerInventoryTransferDestination {
    Owner(LedgerOwnerScope),
    External,
}

#[derive(SpacetimeType)]
pub struct LedgerInventoryTransferCompletion {
    pub approved_by_user_id: Option<u64>,
    pub approved_at: Timestamp,
    pub completed_at: Timestamp,
    // A full internal move can reuse the source item; an external move has no destination item.
    pub destination_item_id: Option<u64>,
}

#[derive(SpacetimeType)]
pub enum LedgerInventoryTransferState {
    Pending,
    Rejected(LedgerTransferRejection),
    Completed(LedgerInventoryTransferCompletion),
}

#[table(
    accessor = ledger_inventory_transfer_request,
    private,
    index(accessor = by_source_cycle, btree(columns = [source_owner, wipe_cycle_id])),
    index(accessor = by_destination_cycle, btree(columns = [destination, wipe_cycle_id]))
)]
pub struct LedgerInventoryTransferRequest {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub requested_by_user_id: u64,
    pub source_owner: LedgerOwnerScope,
    pub destination: LedgerInventoryTransferDestination,
    pub wipe_cycle_id: u64,
    // Legacy completed external moves may have lost the source row and its ID.
    #[index(btree)]
    pub source_item_id: Option<u64>,
    pub item_label: String,
    pub quantity_1e4: u64,
    pub unit_label: Option<String>,
    pub notes: Option<String>,
    pub requested_at: Timestamp,
    pub state: LedgerInventoryTransferState,
}
