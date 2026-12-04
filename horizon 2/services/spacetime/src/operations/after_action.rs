use super::OperationParticipant;
use spacetimedb::{SpacetimeType, Timestamp, table};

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

#[derive(SpacetimeType)]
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
    #[allow(dead_code)]
    pub fn new(report_id: u64, user_id: u64, outcome: OperationAttendanceOutcome) -> Self {
        Self {
            attendance_key: OperationParticipant::key(report_id, user_id),
            report_id,
            user_id,
            outcome,
        }
    }
}
