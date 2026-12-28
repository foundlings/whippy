use super::LINT;
use crate::string_sites::reports;

#[test]
fn matches_same_ascii_conversion_and_leaves_other_comparisons_alone() {
    assert!(reports(
        "a.to_ascii_lowercase() == b.to_ascii_lowercase()",
        &LINT
    ));
    assert!(!reports(
        "a.to_ascii_lowercase() == b.to_ascii_uppercase()",
        &LINT
    ));
    assert!(!reports("a.to_lowercase() == b.to_lowercase()", &LINT));
}
