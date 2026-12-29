use super::LINT;
use crate::string_sites::reports;

#[test]
fn requires_distinct_character_inputs_and_equal_outputs() {
    assert!(reports("s.replace('a', \"x\").replace('b', \"x\")", &LINT));
    assert!(!reports("s.replace('a', \"x\").replace('b', \"y\")", &LINT));
    assert!(!reports(
        "s.replace(\"a\", \"x\").replace(\"b\", \"x\")",
        &LINT
    ));
}
