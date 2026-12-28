use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn requires_exported_invoked_macro_and_unsafe_metavariable() {
    let parsed = SourceFile::parse(
        "#[macro_export] macro_rules! bad { ($value:expr) => { unsafe { $value } }; } bad!(1); #[macro_export] macro_rules! good { () => { unsafe { $crate::item } }; } #[macro_export] macro_rules! shared { ($value:expr) => {{ $value; unsafe { $value } }}; } shared!(3); #[doc(hidden)] #[macro_export] macro_rules! hidden { ($value:expr) => { unsafe { $value } }; } hidden!(2);",
        Edition::CURRENT,
    );
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .flat_map(|node| check(&node, parsed.tree().syntax()))
            .count(),
        1,
    );
}
