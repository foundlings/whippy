use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_direct_function_reference_parameters() {
    let source = SourceFile::parse(
        "fn read(_: &i32) {} fn write(_: &mut i32) {} fn f() { read(&mut 1); write(&mut 2); }",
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
