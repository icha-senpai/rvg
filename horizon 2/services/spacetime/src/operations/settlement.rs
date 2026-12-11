use spacetimedb::{LocalReadOnly, SpacetimeType, Timestamp, table};

mod draft;

use super::OperationParticipant;
use crate::ledger::{LedgerOwnerScope, inventory::LedgerInventorySource};

#[derive(SpacetimeType)]
pub struct OperationSettlementPrepLine {
    pub recipient: Option<LedgerOwnerScope>,
    pub amount_minor: Option<i64>,
    pub notes: Option<String>,
}

#[table(accessor = operation_settlement_prep, private)]
pub struct OperationSettlementPrep {
    #[primary_key]
    pub operation_id: u64,
    pub money_lines: Vec<OperationSettlementPrepLine>,
    pub updated_by_user_id: Option<u64>,
    pub updated_at: Timestamp,
}

#[derive(SpacetimeType)]
pub struct OperationSettlementFinalization {
    pub finalized_by_user_id: Option<u64>,
    pub finalized_at: Timestamp,
}

#[derive(SpacetimeType)]
pub struct OperationSettlementReopen {
    // Horizon 1 cleared these fields on reopen.
    pub finalization: Option<OperationSettlementFinalization>,
    pub reopened_by_user_id: Option<u64>,
    pub reopened_at: Timestamp,
}

#[derive(SpacetimeType)]
pub enum OperationSettlementState {
    Draft,
    Finalized(OperationSettlementFinalization),
    Reopened(OperationSettlementReopen),
}

#[table(
    accessor = operation_settlement,
    private,
    index(accessor = by_operation_revision, btree(columns = [operation_id, id]))
)]
pub struct OperationSettlement {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub operation_id: u64,
    pub attendance_report_id: Option<u64>,
    pub wipe_cycle_id: Option<u64>,
    pub state: OperationSettlementState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub(super) fn latest_settlement(
    db: &LocalReadOnly,
    operation_id: u64,
) -> Option<OperationSettlement> {
    db.operation_settlement()
        .by_operation_revision()
        .filter(operation_id)
        .max_by_key(|row| row.id)
}

#[derive(SpacetimeType)]
pub struct OperationSettlementFunds {
    pub amount_minor: Option<i64>,
    pub receipt_id: Option<u64>,
}

#[derive(SpacetimeType)]
pub struct OperationSettlementLoot {
    pub source: Option<LedgerInventorySource>,
    pub quantity_1e4: Option<u64>,
    pub unit_label: Option<String>,
    pub inventory_item_id: Option<u64>,
}

#[derive(SpacetimeType)]
pub enum OperationSettlementAllocationKind {
    Funds(OperationSettlementFunds),
    Loot(OperationSettlementLoot),
}

#[table(
    accessor = operation_settlement_allocation,
    private,
    index(accessor = by_settlement_order, btree(columns = [settlement_id, sort_order]))
)]
pub struct OperationSettlementAllocation {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub settlement_id: u64,
    pub sort_order: u32,
    pub recipient: Option<LedgerOwnerScope>,
    pub kind: OperationSettlementAllocationKind,
    pub notes: Option<String>,
}

#[table(accessor = operation_balance_observation, private)]
pub struct OperationBalanceObservation {
    #[primary_key]
    observation_key: u128,
    #[index(btree)]
    pub operation_id: u64,
    pub user_id: u64,
    // Legacy runtime observations are whole aUEC, not payout or ledger entries.
    pub starting_auec: Option<u64>,
    pub ending_auec: Option<u64>,
}

impl OperationBalanceObservation {
    #[allow(dead_code)]
    pub fn new(
        operation_id: u64,
        user_id: u64,
        starting_auec: Option<u64>,
        ending_auec: Option<u64>,
    ) -> Self {
        Self {
            observation_key: OperationParticipant::key(operation_id, user_id),
            operation_id,
            user_id,
            starting_auec,
            ending_auec,
        }
    }
}
