use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn finds_references_on_binary_operands() {
    let source = SourceFile::parse(
        "fn f() { let _ = &1 - &2; let _ = 1 - 2; }",
        Edition::CURRENT,
    );
    let candidates = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
}
