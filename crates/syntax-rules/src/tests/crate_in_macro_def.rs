use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn distinguishes_exported_hygiene() {
    let parsed = SourceFile::parse(
        "#[macro_export] macro_rules! bad { () => { crate::item }; } #[macro_export] macro_rules! good { () => { $crate::item }; }",
        Edition::CURRENT,
    );
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        1,
    );
}
