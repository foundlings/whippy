use super::matches;

#[test]
fn a_crate_and_name_reaches_the_export_wherever_it_is_defined() {
    assert!(matches("std::println", "std::println"));
    assert!(matches("std::println", "std::macros::println"));
    assert!(!matches("std::println", "other::println"));
    assert!(!matches("std::println", "std::eprintln"));
    assert!(!matches("a::b::c", "a::d::c"));
}
