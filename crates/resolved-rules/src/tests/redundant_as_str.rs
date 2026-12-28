use super::LINT;
use crate::string_sites::reports;

#[test]
fn selects_only_the_intended_written_shape() {
    assert!(reports("s.as_str().as_bytes()", &LINT));
    assert!(!reports("s.as_str().trim()", &LINT));
}
