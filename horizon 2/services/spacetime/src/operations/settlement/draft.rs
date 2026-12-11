use std::collections::BTreeMap;

use spacetimedb::{
    CtxDbRead, LocalReadOnly, ReducerContext, SpacetimeType, Table, Timestamp, ViewContext,
    reducer, view,
};

use super::{
    OperationSettlement, OperationSettlementAllocation, OperationSettlementAllocationKind,
    OperationSettlementFunds, OperationSettlementLoot, OperationSettlementState, latest_settlement,
    operation_settlement, operation_settlement_allocation, operation_settlement_allocation__view,
};
use crate::ledger::{LedgerOwnerScope, inventory::LedgerInventorySource, ledger_wipe_cycle__view};
use crate::operations::after_action::{OperationAttendanceOutcome, latest_report, report_verdicts};
use crate::operations::reads::OperationActor;
use crate::operations::workflow::{NOT_ACCESSIBLE, optional};
use crate::operations::{
    Operation, OperationStatus, operation, operation__view, operation_audience_squadron__view,
};
use crate::squadrons::squadron__view;
use crate::uex::{UexCatalogKind, UexCatalogReference, uex_catalog_entry__view};
use crate::users::horizon_user__view;

#[derive(SpacetimeType, PartialEq, Eq)]
pub struct SettlementDraftLine {
    pub recipient: Option<LedgerOwnerScope>,
    pub kind: SettlementDraftLineKind,
    pub notes: Option<String>,
}

#[derive(SpacetimeType, PartialEq, Eq)]
pub enum SettlementDraftLineKind {
    Funds(Option<i64>),
    Loot(SettlementDraftLoot),
}

#[derive(SpacetimeType, PartialEq, Eq)]
pub struct SettlementDraftLoot {
    pub source: Option<LedgerInventorySource>,
    pub quantity_1e4: Option<u64>,
    pub unit_label: Option<String>,
}

#[reducer]
fn save_operation_settlement_draft(
    ctx: &ReducerContext,
    operation_id: u64,
    expected_settlement_id: Option<u64>,
    attendance_report_id: u64,
    wipe_cycle_id: u64,
    lines: Vec<SettlementDraftLine>,
) -> Result<(), String> {
    let db = ctx.db_read_only();
    let actor = OperationActor::resolve(db, ctx.sender()).ok_or(NOT_ACCESSIBLE)?;
    let operation = ctx
        .db
        .operation()
        .id()
        .find(operation_id)
        .filter(|row| actor.can_manage_roster(db, row.owner_squadron_id))
        .ok_or(NOT_ACCESSIBLE)?;
    if operation.status != OperationStatus::Completed {
        return Err("settlement drafts require a completed operation".into());
    }
    let current = latest_settlement(db, operation_id);
    if current
        .as_ref()
        .is_some_and(|row| matches!(row.state, OperationSettlementState::Finalized(_)))
    {
        return Err("settlement is finalized".into());
    }
    if latest_report(db, operation_id).is_none_or(|row| row.id != attendance_report_id) {
        return Err("select the latest reviewed attendance report for this operation".into());
    }
    if db.ledger_wipe_cycle().id().find(wipe_cycle_id).is_none() {
        return Err("ledger wipe cycle does not exist".into());
    }
    let attendees = eligible_attendees(db, Some(attendance_report_id));
    let squadrons = eligible_squadrons(db, &operation);
    let lines = lines
        .into_iter()
        .map(|line| validate_line(db, &attendees, &squadrons, line))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(row) = &current
        && matches!(row.state, OperationSettlementState::Draft)
        && row.attendance_report_id == Some(attendance_report_id)
        && row.wipe_cycle_id == Some(wipe_cycle_id)
        && draft_lines(db, row.id) == lines
    {
        return Ok(());
    }
    if current.as_ref().map(|row| row.id) != expected_settlement_id {
        return Err("settlement draft changed; reload before editing".into());
    }

    let settled = ctx.db.operation_settlement().insert(OperationSettlement {
        id: 0,
        operation_id,
        attendance_report_id: Some(attendance_report_id),
        wipe_cycle_id: Some(wipe_cycle_id),
        state: OperationSettlementState::Draft,
        created_at: ctx.timestamp,
        updated_at: ctx.timestamp,
    });
    for (position, line) in lines.into_iter().enumerate() {
        let sort_order = u32::try_from(position).map_err(|_| "too many settlement lines")?;
        ctx.db
            .operation_settlement_allocation()
            .insert(OperationSettlementAllocation {
                id: 0,
                settlement_id: settled.id,
                sort_order,
                recipient: line.recipient,
                notes: line.notes,
                kind: match line.kind {
                    SettlementDraftLineKind::Funds(amount_minor) => {
                        OperationSettlementAllocationKind::Funds(OperationSettlementFunds {
                            amount_minor,
                            receipt_id: None,
                        })
                    }
                    SettlementDraftLineKind::Loot(loot) => {
                        OperationSettlementAllocationKind::Loot(OperationSettlementLoot {
                            source: loot.source,
                            quantity_1e4: loot.quantity_1e4,
                            unit_label: loot.unit_label,
                            inventory_item_id: None,
                        })
                    }
                },
            });
    }
    Ok(())
}

fn eligible_attendees(db: &LocalReadOnly, report_id: Option<u64>) -> Vec<u64> {
    report_verdicts(db, report_id)
        .into_iter()
        .filter(|(id, outcome)| {
            *outcome == OperationAttendanceOutcome::Attended
                && db.horizon_user().id().find(*id).is_some()
        })
        .map(|(id, _)| id)
        .collect()
}

fn eligible_squadrons(db: &LocalReadOnly, operation: &Operation) -> Vec<u64> {
    let mut ids: Vec<_> = operation
        .owner_squadron_id
        .into_iter()
        .chain(
            db.operation_audience_squadron()
                .by_operation()
                .filter(operation.id)
                .map(|row| row.squadron_id),
        )
        .filter(|id| db.squadron().id().find(*id).is_some())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn validate_line(
    db: &LocalReadOnly,
    attendees: &[u64],
    squadrons: &[u64],
    mut line: SettlementDraftLine,
) -> Result<SettlementDraftLine, String> {
    match line.recipient {
        Some(LedgerOwnerScope::Personal(id)) if attendees.binary_search(&id).is_err() => {
            return Err("personal allocation requires a reviewed attended recipient".into());
        }
        Some(LedgerOwnerScope::Squadron(id)) if squadrons.binary_search(&id).is_err() => {
            return Err("squadron allocation requires the owning or an audience squadron".into());
        }
        _ => {}
    }
    line.notes = optional(line.notes, 5000, "settlement notes")?;
    match &mut line.kind {
        SettlementDraftLineKind::Funds(Some(amount)) if *amount <= 0 => {
            return Err("payout amount must be positive when provided".into());
        }
        SettlementDraftLineKind::Loot(loot) => {
            if loot.quantity_1e4 == Some(0) {
                return Err("loot quantity must be positive when provided".into());
            }
            let reference = match loot.source {
                Some(LedgerInventorySource::Item(id) | LedgerInventorySource::Component(id)) => {
                    Some(UexCatalogReference {
                        kind: UexCatalogKind::Item,
                        uex_id: id,
                    })
                }
                Some(LedgerInventorySource::Commodity(id)) => Some(UexCatalogReference {
                    kind: UexCatalogKind::Commodity,
                    uex_id: id,
                }),
                _ => None,
            };
            if reference.is_some_and(|reference| {
                db.uex_catalog_entry()
                    .catalog_key()
                    .find(reference.key())
                    .is_none()
            }) {
                return Err("loot source does not exist in its catalog".into());
            }
            loot.unit_label = optional(loot.unit_label.take(), 100, "loot unit")?;
        }
        _ => {}
    }
    Ok(line)
}

fn draft_lines(db: &LocalReadOnly, id: u64) -> Vec<SettlementDraftLine> {
    let mut rows: Vec<_> = db
        .operation_settlement_allocation()
        .by_settlement_order()
        .filter(id)
        .collect();
    rows.sort_unstable_by_key(|row| (row.sort_order, row.id));
    rows.into_iter()
        .map(|row| SettlementDraftLine {
            recipient: row.recipient,
            notes: row.notes,
            kind: match row.kind {
                OperationSettlementAllocationKind::Funds(funds) => {
                    SettlementDraftLineKind::Funds(funds.amount_minor)
                }
                OperationSettlementAllocationKind::Loot(loot) => {
                    SettlementDraftLineKind::Loot(SettlementDraftLoot {
                        source: loot.source,
                        quantity_1e4: loot.quantity_1e4,
                        unit_label: loot.unit_label,
                    })
                }
            },
        })
        .collect()
}

#[derive(SpacetimeType)]
pub struct VisibleOperationSettlementDraft {
    pub operation_id: u64,
    pub latest_attendance_report_id: Option<u64>,
    pub eligible_user_ids: Vec<u64>,
    pub eligible_squadron_ids: Vec<u64>,
    pub current: Option<VisibleSettlementRevision>,
}

#[derive(SpacetimeType)]
pub struct VisibleSettlementRevision {
    pub id: u64,
    pub attendance_report_id: Option<u64>,
    pub wipe_cycle_id: Option<u64>,
    pub state: OperationSettlementState,
    pub lines: Vec<SettlementDraftLine>,
}

fn managed_completed<'a>(
    db: &'a LocalReadOnly,
    actor: &'a OperationActor,
) -> impl Iterator<Item = Operation> + 'a {
    let mut scopes = BTreeMap::new();
    db.operation()
        .starts_at()
        .filter(Timestamp::UNIX_EPOCH..)
        .filter(move |row| {
            row.status == OperationStatus::Completed
                && *scopes
                    .entry(row.owner_squadron_id)
                    .or_insert_with(|| actor.can_manage_roster(db, row.owner_squadron_id))
        })
}

#[view(accessor = operation_settlement_drafts, public)]
fn operation_settlement_drafts(ctx: &ViewContext) -> Vec<VisibleOperationSettlementDraft> {
    let db = &ctx.db;
    let Some(actor) = OperationActor::resolve(db, ctx.sender()) else {
        return Vec::new();
    };
    managed_completed(db, &actor)
        .map(|operation| {
            let latest_attendance_report_id =
                latest_report(db, operation.id).map(|report| report.id);
            VisibleOperationSettlementDraft {
                operation_id: operation.id,
                latest_attendance_report_id,
                eligible_user_ids: eligible_attendees(db, latest_attendance_report_id),
                eligible_squadron_ids: eligible_squadrons(db, &operation),
                current: latest_settlement(db, operation.id).map(|row| VisibleSettlementRevision {
                    id: row.id,
                    attendance_report_id: row.attendance_report_id,
                    wipe_cycle_id: row.wipe_cycle_id,
                    state: row.state,
                    lines: draft_lines(db, row.id),
                }),
            }
        })
        .collect()
}

#[derive(SpacetimeType)]
pub struct SettlementWipeCycleOption {
    pub id: u64,
    pub name: String,
    pub is_current: bool,
}

#[view(accessor = settlement_wipe_cycle_options, public)]
fn settlement_wipe_cycle_options(ctx: &ViewContext) -> Vec<SettlementWipeCycleOption> {
    let db = &ctx.db;
    let Some(actor) = OperationActor::resolve(db, ctx.sender()) else {
        return Vec::new();
    };
    if managed_completed(db, &actor).next().is_none() {
        return Vec::new();
    }
    db.ledger_wipe_cycle()
        .created_at()
        .filter(Timestamp::UNIX_EPOCH..)
        .map(|row| SettlementWipeCycleOption {
            id: row.id,
            name: row.name,
            is_current: row.is_current,
        })
        .collect()
}
