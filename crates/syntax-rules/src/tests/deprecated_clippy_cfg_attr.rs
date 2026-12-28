use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn written_predicate_atoms_include_raw_strings_and_negations() {
    let source = r#"#[cfg_attr(not(any(feature = r"cargo-clippy", clippy)), cfg(feature = "cargo-clippy"))] fn f() {}"#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let mut candidates = Vec::new();
    for meta in parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Attr::cast)
        .filter_map(|attr| attr.meta())
    {
        super::check(&meta, &mut candidates);
    }
    let text = candidates
        .iter()
        .filter_map(|candidate| {
            source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
        })
        .collect::<Vec<_>>();
    assert_eq!(text, [r#"feature = r"cargo-clippy""#]);
}
