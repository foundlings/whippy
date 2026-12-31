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


#[test]
fn direct_return_skips_local_item_and_marks_next_executable_statement() {
    let source = "fn f() { return helper(); fn helper() {} let obsolete = 5; }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let statement = "let obsolete = 5;";
    let expected = source.find(statement).map(|offset| {
        let start = ra_ap_syntax::TextSize::from(offset as u32);
        let end = ra_ap_syntax::TextSize::from((offset + statement.len()) as u32);
        ra_ap_syntax::TextRange::new(start, end)
    });
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(found.first().map(|candidate| candidate.range), expected);
}
