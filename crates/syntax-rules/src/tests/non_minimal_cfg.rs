use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn only_written_cfg_groups_outside_negation_are_checked() {
    let source = "#[cfg(any(any(unix), not(all(windows)), all()))] #[cfg_attr(all(), doc = \"a\")] fn f() {}";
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
    assert_eq!(text, ["any(unix)", "all()"]);
}
