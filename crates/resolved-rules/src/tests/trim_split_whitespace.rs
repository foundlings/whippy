use super::LINT;
use crate::string_sites::reports;

#[test]
fn selects_only_the_intended_written_shape() {
    assert!(reports("s.trim_end().split_whitespace()", &LINT));
    assert!(!reports("s.trim_end().split_ascii_whitespace()", &LINT));
}
