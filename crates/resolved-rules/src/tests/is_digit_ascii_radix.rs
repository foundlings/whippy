use crate::{is_digit_ascii_radix::LINT, string_sites::reports};

#[test]
fn accepts_only_ascii_radices() {
    assert!(reports("c.is_digit(10)", &LINT));
    assert!(reports("c.is_digit(16)", &LINT));
    assert!(!reports("c.is_digit(11)", &LINT));
}
