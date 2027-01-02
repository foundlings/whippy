use super::canonical;

#[test]
fn maps_only_the_six_supported_direct_reexports() {
    assert_eq!(canonical("cmp", "Ordering"), Some("cmp::Ordering"));
    assert_eq!(canonical("option", "Option"), Some("option::Option"));
    assert_eq!(canonical("result", "Result"), Some("result::Result"));
    assert_eq!(canonical("time", "Duration"), Some("time::Duration"));
    assert_eq!(
        canonical("marker", "PhantomData"),
        Some("marker::PhantomData")
    );
    assert_eq!(
        canonical("num", "NonZeroU8"),
        Some("num::nonzero::NonZeroU8")
    );
}

#[test]
fn rejects_unsupported_or_mismatched_pairs() {
    assert_eq!(canonical("collections", "Bound"), None);
    assert_eq!(canonical("vec", "Vec"), None);
    assert_eq!(canonical("cmp", "Option"), None);
    assert_eq!(canonical("", "Ordering"), None);
}
