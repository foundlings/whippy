use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_single_line_condition_blocks() {
    let tree = SourceFile::parse(
        "fn f(flag: bool) { if { flag } {}; while { flag } { break; } }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(sites, ["{ flag }", "{ flag }"]);
}

#[test]
fn keeps_multiline_and_unsafe_blocks() {
    let tree = SourceFile::parse(
        "fn f(flag: bool) { if {\nflag\n} {}; if unsafe { flag } {}; }",
        Edition::Edition2024,
    )
    .tree();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .next()
            .is_none()
    );
}
