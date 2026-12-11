use std::collections::BTreeMap;

use spacetimedb::{
    CtxDbRead, LocalReadOnly, ReducerContext, SpacetimeType, Table, Timestamp, ViewContext,
    reducer, table, view,
};

use super::reads::OperationActor;
use super::runtime::{
    OperationRuntimeSource, OperationRuntimeStatus, operation_runtime_member__view,
};
use super::settlement::{OperationSettlementState, latest_settlement};
use super::workflow::{NOT_ACCESSIBLE, optional};
use super::{
    OperationParticipant, OperationStatus, operation, operation__view, operation_participant__view,
};
use crate::users::horizon_user__view;

#[table(
    accessor = operation_after_action_report,
    private,
    index(accessor = by_operation_revision, btree(columns = [operation_id, id]))
)]
pub struct OperationAfterActionReport {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub operation_id: u64,
    pub body: Option<String>,
    // A retained Horizon 1 report may not have a recorded editor.
    pub recorded_by_user_id: Option<u64>,
    pub recorded_at: Timestamp,
}

#[derive(SpacetimeType, Clone, Copy, PartialEq, Eq)]
pub enum OperationAttendanceOutcome {
    Attended,
    NoShow,
    SignedOffEarly,
    Excused,
}

#[table(
    accessor = operation_report_attendance,
    private,
    index(accessor = by_report_user, btree(columns = [report_id, user_id]))
)]
pub struct OperationReportAttendance {
    #[primary_key]
    attendance_key: u128,
    pub report_id: u64,
    pub user_id: u64,
    pub outcome: OperationAttendanceOutcome,
}

impl OperationReportAttendance {
    // Writers use a derived key so a member cannot have two outcomes in one revision.
    pub fn new(report_id: u64, user_id: u64, outcome: OperationAttendanceOutcome) -> Self {
        Self {
            attendance_key: OperationParticipant::key(report_id, user_id),
            report_id,
            user_id,
            outcome,
        }
    }
}

#[derive(SpacetimeType)]
pub struct OperationAttendanceVerdict {
    pub user_id: u64,
    pub outcome: OperationAttendanceOutcome,
}

#[reducer]
fn save_operation_after_action_review(
    ctx: &ReducerContext,
    operation_id: u64,
    expected_report_id: Option<u64>,
    body: Option<String>,
    verdicts: Vec<OperationAttendanceVerdict>,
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
        return Err("after-action review requires a completed operation".into());
    }
    let body = optional(body, 20_000, "after-action report")?;
    let mut next = BTreeMap::new();
    for verdict in verdicts {
        if next.insert(verdict.user_id, verdict.outcome).is_some() {
            return Err("each user may have only one attendance verdict".into());
        }
    }
    let current = latest_report(db, operation_id);
    let current_id = current.as_ref().map(|report| report.id);
    let previous = report_verdicts(db, current_id);
    if current.as_ref().is_some_and(|report| report.body == body) && next == previous {
        return Ok(());
    }
    if expected_report_id != current_id {
        return Err("after-action report changed; reload before editing".into());
    }
    if previous != next && attendance_locked(db, operation_id) {
        return Err("attendance is locked by the finalized settlement".into());
    }
    if next.keys().any(|&id| {
        db.horizon_user().id().find(id).is_none()
            || !(previous.contains_key(&id) || has_participation_evidence(db, operation_id, id))
    }) {
        return Err("attendance verdict requires an operation participant".into());
    }

    let report = ctx
        .db
        .operation_after_action_report()
        .insert(OperationAfterActionReport {
            id: 0,
            operation_id,
            body,
            recorded_by_user_id: Some(actor.user_id()),
            recorded_at: ctx.timestamp,
        });
    for (user_id, outcome) in next {
        ctx.db
            .operation_report_attendance()
            .insert(OperationReportAttendance::new(report.id, user_id, outcome));
    }
    Ok(())
}

pub(super) fn latest_report(
    db: &LocalReadOnly,
    operation_id: u64,
) -> Option<OperationAfterActionReport> {
    db.operation_after_action_report()
        .by_operation_revision()
        .filter(operation_id)
        .max_by_key(|row| row.id)
}

pub(super) fn report_verdicts(
    db: &LocalReadOnly,
    report_id: Option<u64>,
) -> BTreeMap<u64, OperationAttendanceOutcome> {
    report_id
        .into_iter()
        .flat_map(|id| db.operation_report_attendance().by_report_user().filter(id))
        .map(|row| (row.user_id, row.outcome))
        .collect()
}

fn attendance_locked(db: &LocalReadOnly, operation_id: u64) -> bool {
    latest_settlement(db, operation_id)
        .is_some_and(|row| matches!(row.state, OperationSettlementState::Finalized(_)))
}

fn has_participation_evidence(db: &LocalReadOnly, operation_id: u64, user_id: u64) -> bool {
    has_signup(db, operation_id, user_id) || has_runtime_entry(db, operation_id, user_id)
}

pub(super) fn has_signup(db: &LocalReadOnly, operation_id: u64, user_id: u64) -> bool {
    db.operation_participant()
        .signup_key()
        .find(OperationParticipant::key(operation_id, user_id))
        .is_some()
}

fn has_runtime_entry(db: &LocalReadOnly, operation_id: u64, user_id: u64) -> bool {
    db.operation_runtime_member()
        .by_operation_user()
        .filter((operation_id, user_id))
        .next()
        .is_some()
}

#[derive(SpacetimeType)]
pub struct OperationAfterActionReview {
    pub operation_id: u64,
    pub report_id: Option<u64>,
    pub body: Option<String>,
    pub recorded_by_user_id: Option<u64>,
    pub recorded_at: Option<Timestamp>,
    pub attendance_locked: bool,
    pub candidates: Vec<OperationReviewCandidate>,
}

#[derive(SpacetimeType, Default)]
pub struct OperationReviewCandidate {
    pub user_id: u64,
    pub signup: Option<OperationReviewSignup>,
    pub runtime: Option<OperationReviewRuntime>,
    pub outcome: Option<OperationAttendanceOutcome>,
}

#[derive(SpacetimeType)]
pub struct OperationReviewSignup {
    pub signed_off_at: Option<Timestamp>,
}

#[derive(SpacetimeType)]
pub struct OperationReviewRuntime {
    pub source: OperationRuntimeSource,
    pub status: OperationRuntimeStatus,
    pub last_confirmed_present_at: Option<Timestamp>,
    pub notes: Option<String>,
}

fn review_candidates(
    db: &LocalReadOnly,
    operation_id: u64,
    verdicts: BTreeMap<u64, OperationAttendanceOutcome>,
) -> BTreeMap<u64, OperationReviewCandidate> {
    let mut candidates: BTreeMap<u64, OperationReviewCandidate> = BTreeMap::new();
    for row in db
        .operation_participant()
        .by_operation_user()
        .filter(operation_id)
    {
        candidates.entry(row.user_id).or_default().signup = Some(OperationReviewSignup {
            signed_off_at: row.signed_off_at,
        });
    }
    for row in db
        .operation_runtime_member()
        .by_operation_user()
        .filter(operation_id)
    {
        candidates.entry(row.user_id).or_default().runtime = Some(OperationReviewRuntime {
            source: row.source,
            status: row.status,
            last_confirmed_present_at: row.last_confirmed_present_at,
            notes: row.notes,
        });
    }
    for (user_id, outcome) in verdicts {
        candidates.entry(user_id).or_default().outcome = Some(outcome);
    }
    for (&user_id, candidate) in &mut candidates {
        candidate.user_id = user_id;
    }
    candidates
}

#[view(accessor = operation_after_action_reviews, public)]
fn operation_after_action_reviews(ctx: &ViewContext) -> Vec<OperationAfterActionReview> {
    let db = &ctx.db;
    let Some(actor) = OperationActor::resolve(db, ctx.sender()) else {
        return Vec::new();
    };
    let mut scopes = BTreeMap::new();
    db.operation()
        .starts_at()
        .filter(Timestamp::UNIX_EPOCH..)
        .filter(|row| {
            row.status == OperationStatus::Completed
                && *scopes
                    .entry(row.owner_squadron_id)
                    .or_insert_with(|| actor.can_manage_roster(db, row.owner_squadron_id))
        })
        .map(|row| {
            let latest = latest_report(db, row.id);
            let report_id = latest.as_ref().map(|report| report.id);
            let recorded_by_user_id = latest
                .as_ref()
                .and_then(|report| report.recorded_by_user_id);
            let recorded_at = latest.as_ref().map(|report| report.recorded_at);
            let candidates = review_candidates(db, row.id, report_verdicts(db, report_id));
            OperationAfterActionReview {
                operation_id: row.id,
                report_id,
                body: latest.and_then(|report| report.body),
                recorded_by_user_id,
                recorded_at,
                attendance_locked: attendance_locked(db, row.id),
                candidates: candidates.into_values().collect(),
            }
        })
        .collect()
}

#[derive(SpacetimeType)]
pub struct OwnReviewedOperationAttendance {
    pub operation_id: u64,
    pub report_id: Option<u64>,
    pub outcome: Option<OperationAttendanceOutcome>,
}

// Callers check completion and audience access before reading the verdict.
pub(super) fn own_attendance(
    db: &LocalReadOnly,
    operation_id: u64,
    user_id: u64,
    signed_up: bool,
) -> Option<OwnReviewedOperationAttendance> {
    let report_id = latest_report(db, operation_id).map(|report| report.id);
    let outcome = report_id
        .and_then(|id| {
            db.operation_report_attendance()
                .by_report_user()
                .filter((id, user_id))
                .next()
        })
        .map(|att| att.outcome);
    (outcome.is_some() || signed_up || has_runtime_entry(db, operation_id, user_id)).then_some(
        OwnReviewedOperationAttendance {
            operation_id,
            report_id,
            outcome,
        },
    )
}

#[view(accessor = my_operation_attendance, public)]
fn my_operation_attendance(ctx: &ViewContext) -> Vec<OwnReviewedOperationAttendance> {
    let db = &ctx.db;
    let Some(actor) = OperationActor::resolve(db, ctx.sender()) else {
        return Vec::new();
    };
    let user_id = actor.user_id();
    db.operation()
        .starts_at()
        .filter(Timestamp::UNIX_EPOCH..)
        .filter(|row| row.status == OperationStatus::Completed && actor.in_audience(db, row))
        .filter_map(|row| own_attendance(db, row.id, user_id, has_signup(db, row.id, user_id)))
        .collect()
}
