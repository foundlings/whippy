use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_bare_semicolon_terminated_paths() {
    let tree = SourceFile::parse(
        "fn f() { path; module::item; let _ = path; }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(sites, ["path", "module::item"]);
}

#[test]
fn leaves_calls_and_tail_paths_alone() {
    let tree = SourceFile::parse("fn f() { path(); path }", Edition::Edition2024).tree();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .next()
            .is_none()
    );
}
