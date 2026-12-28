use super::LINT;
use crate::string_sites::reports;

#[test]
fn selects_only_the_intended_written_shape() {
    assert!(reports("s.extend(t.chars())", &LINT));
    assert!(!reports("s.extend(t.chars().skip(1))", &LINT));
}
