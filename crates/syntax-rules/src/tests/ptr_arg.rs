use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_vector_and_string_reference_parameters() {
    let source = SourceFile::parse("fn f(values: &Vec<u8>, name: &String) {}", Edition::CURRENT);
    let candidates = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 2);
    let alias = SourceFile::parse(
        "type Items = Vec<u8>; fn keep(_: &Items) {} struct Vec<T>(T); fn custom(_: &Vec<u8>) {}",
        Edition::CURRENT,
    );
    let candidates = alias
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert!(candidates.is_empty());
}
