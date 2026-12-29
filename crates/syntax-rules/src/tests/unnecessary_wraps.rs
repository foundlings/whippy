use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn requires_the_success_wrapper_on_each_tail() {
    let file = SourceFile::parse(
        "fn both(ok: bool) -> Option<u8> { if ok { Some(9) } else { Some(8) } } fn mixed(ok: bool) -> Option<u8> { if ok { Some(9) } else { None } } fn nested() -> Option<u8> { Some(return None) } pub fn exposed() -> Result<u8, ()> { Ok(9) }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let findings: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(|function| super::check(&function, |_| false))
        .collect();
    assert_eq!(findings.len(), 1);
}

#[test]
fn resolved_result_checks_need_visibility_and_constructor_evidence() {
    let parsed = SourceFile::parse(
        r#"
        pub fn internal() -> Alias<String> { Ok(call(|| format!("x"))) }
        fn test() -> Result<(), E> { assert_eq!(x, 0); Ok(()) }
        fn propagate() -> Result<(), E> { assert!(flag()?); Ok(()) }
        fn unknown() -> Result<(), E> { other!(); Ok(()) }
        fn nested() -> Result<(), E> { assert!(other!()); Ok(()) }
        trait DefaultValue { fn default_value() -> Result<(), E> { Ok(()) } }
        "#,
        Edition::Edition2024,
    );
    let tree = parsed.tree();
    let facts = whippy_evidence::Facts::default();
    let mut names = Vec::new();
    for function in tree.syntax().descendants().filter_map(ast::Fn::cast) {
        if let Some(site) = super::CheckedResult::lower(&function) {
            assert!(site.check(&facts, true).is_none());
            names.push(ra_ap_syntax::ast::HasName::name(&function).map(|name| name.to_string()));
        }
    }
    assert_eq!(names, [Some("internal".into()), Some("test".into())]);
}

#[test]
fn unit_payload_uses_the_shorter_message() {
    let parsed = SourceFile::parse(
        "fn success() -> Result<(), E> { Ok(()) }",
        Edition::Edition2024,
    );
    let tree = parsed.tree();
    let message = tree
        .syntax()
        .descendants()
        .find_map(ast::Fn::cast)
        .and_then(|function| super::check(&function, |_| false))
        .map(|finding| finding.message);
    assert_eq!(message, Some("this function's return value is unnecessary"));
}
