use crate::{manual_strip::LINT, string_sites::reports};

#[test]
fn detects_direct_prefix_slice() {
    assert!(reports("if text.starts_with(\"ab\") { &text[2..] }", &LINT));
    assert!(!reports(
        "if text.starts_with(\"ab\") { &text[1..] }",
        &LINT
    ));
}
