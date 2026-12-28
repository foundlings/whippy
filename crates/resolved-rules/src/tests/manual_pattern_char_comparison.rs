use crate::{manual_pattern_char_comparison::LINT, string_sites::reports};

#[test]
fn detects_character_predicate_patterns() {
    assert!(reports("text.find(|c| c == 'a')", &LINT));
    assert!(!reports("text.find(|c| c > 'a')", &LINT));
}
