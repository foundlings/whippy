use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_unused_labels_and_keeps_direct_targets() {
    let tree = SourceFile::parse(
        "fn f() { 'unused: loop { break; } 'used: loop { break 'used; } }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(sites, ["'unused:"]);
}

#[test]
fn preserves_wildcard_labels() {
    let tree = SourceFile::parse("fn f() { '_: loop { break; } }", Edition::Edition2024).tree();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .next()
            .is_none()
    );
}
