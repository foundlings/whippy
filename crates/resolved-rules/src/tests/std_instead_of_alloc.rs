use super::canonical;

#[test]
fn maps_the_six_supported_std_reexports_to_alloc_paths() {
    assert_eq!(canonical("string", "String"), Some("string::String"));
    assert_eq!(canonical("vec", "Vec"), Some("vec::Vec"));
    assert_eq!(canonical("boxed", "Box"), Some("boxed::Box"));
    assert_eq!(canonical("rc", "Rc"), Some("rc::Rc"));
    assert_eq!(canonical("sync", "Arc"), Some("sync::Arc"));
    assert_eq!(canonical("borrow", "Cow"), Some("borrow::Cow"));
}

#[test]
fn rejects_unsupported_or_mismatched_pairs() {
    assert_eq!(canonical("option", "Option"), None);
    assert_eq!(canonical("sync", "Mutex"), None);
    assert_eq!(canonical("vec", "String"), None);
    assert_eq!(canonical("Vec", "vec"), None);
    assert_eq!(canonical("", "Vec"), None);
}
