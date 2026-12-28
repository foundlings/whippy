use crate::{string_sites::reports, to_digit_is_some::LINT};

#[test]
fn detects_character_conversion_check() {
    assert!(reports("c.to_digit(10).is_some()", &LINT));
    assert!(reports("char::to_digit(c, 10).is_some()", &LINT));
    assert!(!reports("c.to_digit(10).is_none()", &LINT));
}
