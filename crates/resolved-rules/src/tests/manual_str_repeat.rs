use super::LINT;
use crate::string_sites::reports;

#[test]
fn selects_only_the_intended_written_shape() {
    assert!(reports("repeat(text).take(4).collect::<String>()", &LINT));
    assert!(!reports("repeat(text).collect::<String>()", &LINT));
}
