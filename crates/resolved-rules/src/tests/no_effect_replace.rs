use crate::{no_effect_replace::LINT, string_sites::reports};

#[test]
fn detects_equal_replacement_text() {
    assert!(reports("text.replace(\"same\", \"same\")", &LINT));
    assert!(!reports("text.replace(\"old\", \"new\")", &LINT));
}
