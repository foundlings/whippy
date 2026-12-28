use crate::{needless_character_iteration::LINT, string_sites::reports};

#[test]
fn detects_ascii_iteration() {
    assert!(reports("text.chars().all(|c| c.is_ascii())", &LINT));
    assert!(reports("text.chars().any(|c| !c.is_ascii())", &LINT));
    assert!(!reports("text.chars().any(|c| c.is_ascii())", &LINT));
}
