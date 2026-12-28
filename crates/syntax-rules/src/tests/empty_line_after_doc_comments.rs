use super::check;
use crate::attachment_gap::Gap;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn outer_doc_gaps_outside_comments() {
    let source = "//! inner\n\n/// first doc line\n/// second doc line\n\nfn f() {}\n/** kept\n\n */\nfn g() {}";
    let count = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Gap::lower(&node))
        .filter_map(|gap| check(&gap))
        .count();
    assert_eq!(count, 1);
}
