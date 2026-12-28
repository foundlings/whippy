use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn joins_misplaced_comments_on_the_same_item() {
    let source =
        "//! Root\n///! First\n/// Middle\n/**! Last */\nfn f() {}\n#[doc = \"! Text\"]\nfn g() {}";
    let tree = SourceFile::parse(source, Edition::CURRENT).tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(spans, ["///! First\n/// Middle\n/**! Last */"]);
}
