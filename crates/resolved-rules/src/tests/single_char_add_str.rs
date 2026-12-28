use super::LINT;
use crate::string_sites::reports;

#[test]
fn selects_only_the_intended_written_shape() {
    assert!(reports(r#"s.insert_str(0, "λ")"#, &LINT));
    assert!(!reports(r#"s.push_str("λλ")"#, &LINT));
}
