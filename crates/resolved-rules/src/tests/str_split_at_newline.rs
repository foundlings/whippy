use super::LINT;
use crate::string_sites::reports;

#[test]
fn requires_trim_and_a_literal_newline() {
    assert!(reports(r"s.trim().split('\n')", &LINT));
    assert!(!reports(r"s.split('\n')", &LINT));
    assert!(!reports("s.trim().split(delimiter)", &LINT));
}
