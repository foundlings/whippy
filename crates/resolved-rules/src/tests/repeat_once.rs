use super::LINT;
use crate::string_sites::reports;

#[test]
fn selects_only_the_intended_written_shape() {
    assert!(reports("s.repeat(1)", &LINT));
    assert!(!reports("s.repeat(COUNT)", &LINT));
}
