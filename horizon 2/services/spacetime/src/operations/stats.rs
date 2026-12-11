use spacetimedb::{SpacetimeType, Timestamp, ViewContext, view};

use super::after_action::{OperationAttendanceOutcome, has_signup, own_attendance};
use super::lifecycle::{operation_lifecycle__view, reached_published, visible_terminal_operations};
use super::reads::OperationActor;
use super::{OperationOutcome, OperationStatus, operation__view};

#[derive(SpacetimeType, Default)]
pub struct OperationResultStats {
    pub completed: u64,
    pub canceled: u64,
    pub successful: u64,
    pub failed: u64,
    pub unrecorded_outcome: u64,
}

#[view(accessor = operation_result_stats, public)]
fn operation_result_stats(ctx: &ViewContext) -> Option<OperationResultStats> {
    let db = &ctx.db;
    let actor = OperationActor::resolve(db, ctx.sender())?;
    let mut totals = OperationResultStats::default();
    for (row, _, _) in visible_terminal_operations(db, &actor) {
        if row.status == OperationStatus::Canceled {
            totals.canceled += 1;
        } else {
            totals.completed += 1;
            match row.completion_outcome {
                Some(OperationOutcome::Success) => totals.successful += 1,
                Some(OperationOutcome::Failed) => totals.failed += 1,
                None => totals.unrecorded_outcome += 1,
            }
        }
    }
    Some(totals)
}

#[derive(SpacetimeType, Default)]
pub struct OwnOperationParticipationStats {
    pub signups: u64,
    pub attended: u64,
    pub signed_off_early: u64,
    pub no_shows: u64,
    pub excused: u64,
    pub unreviewed: u64,
}

#[view(accessor = my_operation_participation_stats, public)]
fn my_operation_participation_stats(ctx: &ViewContext) -> Option<OwnOperationParticipationStats> {
    let db = &ctx.db;
    let actor = OperationActor::resolve(db, ctx.sender())?;
    let user_id = actor.user_id();
    let mut totals = OwnOperationParticipationStats::default();
    for row in db.operation().starts_at().filter(Timestamp::UNIX_EPOCH..) {
        if row.status == OperationStatus::Draft || !actor.in_audience(db, &row) {
            continue;
        }
        let signed_up = has_signup(db, row.id, user_id);
        if signed_up {
            let lifecycle = (row.status == OperationStatus::Canceled)
                .then(|| db.operation_lifecycle().operation_id().find(row.id))
                .flatten();
            totals.signups += u64::from(reached_published(row.status, lifecycle.as_ref()));
        }
        if row.status != OperationStatus::Completed {
            continue;
        }
        if let Some(attendance) = own_attendance(db, row.id, user_id, signed_up) {
            match attendance.outcome {
                Some(OperationAttendanceOutcome::Attended) => totals.attended += 1,
                Some(OperationAttendanceOutcome::SignedOffEarly) => totals.signed_off_early += 1,
                Some(OperationAttendanceOutcome::NoShow) => totals.no_shows += 1,
                Some(OperationAttendanceOutcome::Excused) => totals.excused += 1,
                None => totals.unreviewed += 1,
            }
        }
    }
    Some(totals)
}
