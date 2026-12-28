use crate::attribute_facts::Item;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn default_abi_only_and_attribute_must_apply() {
    let source = r#"
        #[unsafe(no_mangle)] pub unsafe fn emitted() {}
        #[no_mangle] extern "Rust" fn explicit() {}
        #[unsafe(no_mangle)] extern "C" fn foreign() {}
        #[cfg_attr(any(), unsafe(no_mangle))] fn conditional() {}
    "#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let items = parsed
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ast::Fn::can_cast(node.kind()))
        .filter_map(|node| Item::lower(&node))
        .collect::<Vec<_>>();
    let text = items
        .iter()
        .filter_map(|item| super::check(item.function.as_ref()?, item.active(|_| false)))
        .filter_map(|candidate| {
            source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
        })
        .collect::<Vec<_>>();
    assert_eq!(text, ["pub unsafe fn emitted() {}"]);
    assert_eq!(
        items
            .iter()
            .filter_map(|item| super::check(item.function.as_ref()?, item.active(|_| true)))
            .count(),
        2
    );
}
