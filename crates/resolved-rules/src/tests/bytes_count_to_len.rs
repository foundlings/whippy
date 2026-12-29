use crate::{bytes_count_to_len::LINT, string_sites::reports};

#[test]
fn detects_string_byte_count() {
    assert!(reports("text.bytes().count()", &LINT));
    assert!(!reports("bytes.iter().count()", &LINT));
}
