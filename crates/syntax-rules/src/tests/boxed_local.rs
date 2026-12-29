use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_small_box_parameter_used_through_deref() {
    let source = SourceFile::parse("fn f(value: Box<i32>) -> i32 { *value }", Edition::CURRENT);
    let candidates = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
    let escaping = SourceFile::parse(
        "fn f(value: Box<i32>) -> Box<i32> { value }",
        Edition::CURRENT,
    );
    let candidates = escaping
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert!(candidates.is_empty());
}
