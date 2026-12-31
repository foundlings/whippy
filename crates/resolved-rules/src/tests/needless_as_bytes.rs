use super::LINT;
use crate::string_sites::reports;

#[test]
fn selects_only_the_intended_written_shape() {
    assert!(reports("s.as_bytes().len()", &LINT));
    assert!(!reports("s.as_bytes().first()", &LINT));
}

#[test]
fn recognizes_written_string_byte_lengths_in_println_arguments() {
    assert!(reports(
        "println!(\"len = {}\", \"text\".as_bytes().len());",
        &LINT
    ));
    assert!(reports(
        "println!(\"empty = {}\", value.bytes().is_empty());",
        &LINT
    ));
}
