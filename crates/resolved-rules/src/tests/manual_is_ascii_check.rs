use super::LINT;
use crate::string_sites::reports;

#[test]
fn recognizes_ascii_ranges_and_keeps_other_ranges() {
    assert!(reports("('a'..='z').contains(&character)", &LINT));
    assert!(reports("('0'..='9').contains(&character)", &LINT));
    assert!(!reports("('a'..='f').contains(&character)", &LINT));
    assert!(!reports("('a'..'z').contains(&character)", &LINT));
}
