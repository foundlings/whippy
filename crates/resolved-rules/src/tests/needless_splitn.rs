use super::LINT;
use crate::string_sites::reports;

#[test]
fn checks_only_limits_beyond_requested_items() {
    assert!(reports("s.splitn(4, ',').nth(2)", &LINT));
    assert!(reports("s.rsplitn(3, ',').nth(1)", &LINT));
    assert!(!reports("s.splitn(2, ',').nth(1)", &LINT));
    assert!(!reports("s.splitn(2, ',').next()", &LINT));
}
