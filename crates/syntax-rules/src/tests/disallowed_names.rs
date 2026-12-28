use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn restricts_default_placeholders_to_written_bindings_outside_test_scopes() {
    let source = r#"
        use markers::quux;
        struct Packet { foo: u8 }
        fn demo(foo: u8, packet: Packet) {
            let ref mut baz = 0;
            let (bar, _foo, r#foo, bazaar) = (1, 2, 3, 4);
            let Packet { foo: payload } = packet;
            match 0 { quux => (), _ => () }
        }
        mod other {
            struct foo;
            fn match_unit() { match foo { foo => () } }
        }
        fn test_scope() { fn nested(foo: u8) {} }
    "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut names = super::Names::default();
    let mut test_scopes = Vec::new();
    for node in tree.syntax().descendants() {
        names.observe(&node);
        if let Some(function) = ast::Fn::cast(node)
            && ast::HasName::name(&function).is_some_and(|name| name.text() == "test_scope")
        {
            test_scopes.push(function.syntax().text_range());
        }
    }
    let mut candidates = Vec::new();
    names.finish(&test_scopes, &mut candidates);
    let sites: Vec<_> = candidates
        .iter()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(sites, ["foo", "baz"]);
}
