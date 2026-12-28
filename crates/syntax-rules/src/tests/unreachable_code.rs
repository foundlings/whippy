use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn direct_return_marks_following_statements() {
    let parsed = SourceFile::parse(
        "fn f() { return; let value = 1; value; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 1);
}

#[test]
fn conditional_exit_does_not_mark_a_following_statement() {
    let parsed = SourceFile::parse(
        "fn f(flag: bool) { if flag { return; } let value = 1; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .flat_map(|node| super::check(&node))
            .count(),
        0
    );
}
