use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn identifies_local_tuple_constructors_without_flagging_values() {
    let source = SourceFile::parse(
        "enum Choice { Item(u8) } fn f(value: u8) { let _ = Choice::Item as usize; let _ = value as usize; }",
        Edition::CURRENT,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        1
    );
}
