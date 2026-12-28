use super::check;
use crate::attachment_gap::Gap;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn attribute_gaps_outside_comments() {
    let source = "#[inline]\n// attached\n\nfn f() {}\n#[inline]\n/* kept\n\n */\nfn g() {}";
    let count = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Gap::lower(&node))
        .filter_map(|gap| check(&gap))
        .count();
    assert_eq!(count, 1);
}
