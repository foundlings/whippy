use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn reports_only_tests_without_cfg_test_ancestry() {
    let source = "#[test] fn outside() {} #[cfg(test)] #[test] fn guarded_directly() {} mod plain { #[test] fn nested() {} } #[cfg(test)] mod guarded { mod inner { #[test] fn nested() {} } } fn helper() {}";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());

    let functions = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(|function| super::check(&function))
        .collect::<Vec<_>>();
    assert_eq!(functions.len(), 2);
    assert_eq!(
        functions
            .iter()
            .map(|candidate| candidate.range.start())
            .collect::<Vec<_>>(),
        vec![8.into(), 90.into()],
    );
}

#[test]
fn candidate_range_covers_the_function_without_its_attributes() {
    let source = "#[test]\nfn outside() { assert!(true); }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let candidate = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .find_map(|function| super::check(&function));
    assert!(candidate.is_some_and(|candidate| {
        candidate.range.start() == 8.into() && candidate.range.end() > candidate.range.start()
    }));
}
