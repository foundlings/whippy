use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn needs_const_standard_nonzero_constructor_shape() {
    let source = SourceFile::parse("const VALUE: std::num::NonZeroU32 = unsafe { std::num::NonZeroU32::new_unchecked(1) };", Edition::Edition2024);
    assert_eq!(source.tree().syntax().descendants().filter_map(|node| check(&node)).count(), 1);
}
