use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_matching_field_bindings_only() {
    let source = "struct R { x: i32, y: i32 } fn f(value: R) { let R { x: x, y: other } = value; let R { x: mut x, .. } = value; let R { x, .. } = value; }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let found = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 2);
}
