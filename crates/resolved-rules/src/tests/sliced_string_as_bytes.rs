use super::LINT;
use crate::string_sites::reports;

#[test]
fn selects_only_the_intended_written_shape() {
    assert!(reports("s[..=3].as_bytes()", &LINT));
    assert!(!reports("s[..].as_bytes()", &LINT));
}
