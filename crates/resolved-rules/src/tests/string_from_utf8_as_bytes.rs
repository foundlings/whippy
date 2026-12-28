use super::LINT;
use crate::string_sites::reports;

#[test]
fn selects_only_the_intended_written_shape() {
    assert!(reports("str::from_utf8(&s.as_bytes()[1..3])", &LINT));
    assert!(!reports("str::from_utf8(&s.as_bytes()[..3])", &LINT));
}
