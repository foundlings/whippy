use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_direct_control_and_return_parentheses() {
    let tree = SourceFile::parse(
        "fn f(flag: bool) { if (flag) {}; return (flag); }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(sites, ["(flag)", "(flag)"]);
}

#[test]
fn leaves_nested_and_pattern_parentheses_alone() {
    let tree = SourceFile::parse(
        "fn f(flag: bool) { if ((flag)) {}; let (x) = (1,); }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    assert_eq!(
        sites
            .first()
            .map(|site| tree.syntax().text().slice(site.range).to_string())
            .as_deref(),
        Some("((flag))")
    );
}
