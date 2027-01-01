use crate::{manual_pattern_char_comparison::LINT, string_sites::reports};

#[test]
fn detects_character_predicate_patterns() {
    assert!(reports("text.find(|c| c == 'a')", &LINT));
    assert!(!reports("text.find(|c| c > 'a')", &LINT));
    assert!(reports("text.split(|c| c == delimiter)", &LINT));
    assert!(reports("text.split(|c| delimiter == c)", &LINT));
    assert!(reports("text.splitn(3, |c: char| c == delimiter)", &LINT));
    assert!(!reports("text.split(|c| c == other)", &LINT));
}
