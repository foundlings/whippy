use super::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_loop_and_adapter() {
    let source = SourceFile::parse(
        "fn main() { for (_, n) in it.enumerate() {} it.enumerate().map(|(_, n)| n); }",
        Edition::Edition2024,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| lower(&node))
            .count(),
        2
    );
}
