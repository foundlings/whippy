use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_adjacent_branch_assignments() {
    let parsed = SourceFile::parse(
        "fn f(flag: bool) { let value; if flag { value = 1; } else { value = 2; } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}
