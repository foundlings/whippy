use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_doc_comments_before_let_statements() {
    let tree = SourceFile::parse(
        "fn f() { /// unused\n let value = 1; let _ = value; }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(sites, ["/// unused"]);
}

#[test]
fn leaves_item_docs_alone() {
    let tree = SourceFile::parse("/// item docs\nfn f() {}", Edition::Edition2024).tree();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .next()
            .is_none()
    );
}
