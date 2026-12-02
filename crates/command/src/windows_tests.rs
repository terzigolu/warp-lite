use windows::Win32::System::JobObjects::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

use super::*;

#[test]
fn limits_without_a_breakaway_limit_do_not_permit_breakaway() {
    assert!(!limits_permit_breakaway(JOB_OBJECT_LIMIT(0)));
    assert!(!limits_permit_breakaway(JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE));
}

#[test]
fn either_breakaway_limit_permits_breakaway() {
    assert!(limits_permit_breakaway(JOB_OBJECT_LIMIT_BREAKAWAY_OK));
    assert!(limits_permit_breakaway(
        JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK
    ));
    assert!(limits_permit_breakaway(JOB_OBJECT_LIMIT(
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE.0 | JOB_OBJECT_LIMIT_BREAKAWAY_OK.0
    )));
}
