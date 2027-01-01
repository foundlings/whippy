use super::LINT;
use crate::string_sites::reports;

#[test]
fn compares_decoded_character_and_string_literals() {
    assert!(reports("\"crème\".replace('è', \"è\")", &LINT));
    assert!(reports("\"line\".replace('\\n', \"\\x0a\")", &LINT));
    assert!(reports("\"text\".replace('t', r\"t\")", &LINT));
    assert!(!reports("\"text\".replace('t', \"T\")", &LINT));
    assert!(!reports("\"text\".replace('t', \"tt\")", &LINT));
}

#[test]
fn compares_decoded_string_literals_for_replace_and_replacen() {
    assert!(reports("\"text\".replace(\"\\n\", r\"\n\")", &LINT));
    assert!(reports("\"text\".replacen(\"é\", \"\\u{e9}\", 1)", &LINT));
    assert!(!reports("\"text\".replacen(\"a\", \"b\", 1)", &LINT));
}

#[test]
fn detects_equal_replacement_text() {
    assert!(reports("text.replace(\"same\", \"same\")", &LINT));
    assert!(!reports("text.replace(\"old\", \"new\")", &LINT));
}
