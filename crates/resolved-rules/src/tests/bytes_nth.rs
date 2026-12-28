use crate::{bytes_nth::LINT, string_sites::reports};

#[test]
fn detects_string_byte_nth() {
    assert!(reports("text.bytes().nth(1)", &LINT));
    assert!(!reports("bytes.iter().nth(1)", &LINT));
}
