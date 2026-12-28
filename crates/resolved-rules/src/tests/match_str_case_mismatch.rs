use super::LINT;
use crate::string_sites::reports;

#[test]
fn recognizes_case_changed_string_patterns() {
    assert!(reports(
        "match s.to_lowercase().as_str() { \"YES\" => (), _ => () }",
        &LINT
    ));
    assert!(!reports(
        "match s.to_lowercase().as_str() { \"yes\" => (), _ => () }",
        &LINT
    ));
}
