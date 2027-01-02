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

#[test]
fn accepts_early_success_returns_and_conditional_success_tails() {
    let parsed = SourceFile::parse(
        r#"
        fn option(ok: bool) -> Option<u8> {
            if ok { return Some(1); }
            if ok { Some(2) } else { return Some(3); }
        }
        fn result(ok: bool) -> Result<u8, E> {
            if ok { return Ok(1); }
            discard();
            if ok { Ok(2) } else { return Ok(3); }
        }
        fn option_unit(ok: bool) -> Option<()> {
            if ok { return Some(()); }
            if ok { Some(()) } else { return Some(()); }
        }
        "#,
        Edition::Edition2024,
    );
    let tree = parsed.tree();
    let mut names = Vec::new();
    for function in tree.syntax().descendants().filter_map(ast::Fn::cast) {
        if super::check(&function, |_| false).is_some() {
            names.push(ra_ap_syntax::ast::HasName::name(&function).map(|name| name.to_string()));
        }
    }
    assert_eq!(
        names,
        [
            Some("option".into()),
            Some("result".into()),
            Some("option_unit".into())
        ]
    );
}

#[test]
fn rejects_failing_nested_returns_macros_and_shadowed_constructors() {
    let parsed = SourceFile::parse(
        r#"
        fn failing() -> Option<u8> {
            if flag() { return None; }
            Some(1)
        }
        fn nested_failure() -> Option<u8> {
            Some({ return None; })
        }
        fn hidden_macro() -> Result<u8, E> {
            if flag() { return Ok(1); }
            result_macro!()
        }
        fn shadowed(Ok: fn(u8) -> Result<u8, E>) -> Result<u8, E> {
            if flag() { return Ok(1); }
            Ok(2)
        }
        fn closure_is_separate() -> Option<u8> {
            let inner = || None;
            if flag() { return Some(1); }
            Some(2)
        }
        "#,
        Edition::Edition2024,
    );
    let tree = parsed.tree();
    let mut names = Vec::new();
    for function in tree.syntax().descendants().filter_map(ast::Fn::cast) {
        if super::check(&function, |name| name == "Ok").is_some() {
            names.push(ra_ap_syntax::ast::HasName::name(&function).map(|name| name.to_string()));
        }
    }
    assert_eq!(names, [Some("closure_is_separate".into())]);
}
