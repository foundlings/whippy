use ra_ap_syntax::{
    AstNode, Edition, SourceFile,
    ast::{self, HasName},
};

fn function(source: &str, name: &str) -> Option<ast::Fn> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .find(|function| {
            function
                .name()
                .and_then(|name| name.ident_token())
                .is_some_and(|token| token.text() == name)
        })
}

#[test]
fn finds_type_and_lifetime_bounds_and_preserves_existing_where_clause() {
    let source = "fn convert<'a: 'b, T: Clone + Send = u32>(value: T) -> T where T: Sync { value }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let function = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .next();
    assert!(function.is_some());
    if let Some(function) = function {
        let candidate = super::check(&function).map(|site| site.candidate);
        assert!(candidate.is_some());
        if let Some(candidate) = candidate {
            assert_eq!(
                parsed
                    .tree()
                    .syntax()
                    .text()
                    .slice(candidate.range)
                    .to_string(),
                "<'a: 'b, T: Clone + Send = u32>"
            );
        }
        let edits = super::check(&function).map(|site| site.edits);
        assert!(edits.is_some());
        if let Some(edits) = edits {
            assert_eq!(edits.len(), 3);
            let insert = edits.last();
            assert!(insert.is_some_and(|edit| edit.replacement == ", 'a: 'b, T: Clone + Send"));
        }
    }
}

#[test]
fn inserts_where_clause_after_return_or_parameter_list() {
    for (source, prefix) in [
        (
            "fn value<T: Copy>() -> T { loop {} }",
            "fn value<T: Copy>() -> T",
        ),
        ("fn value<T: Copy>() {}", "fn value<T: Copy>()"),
    ] {
        let parsed = SourceFile::parse(source, Edition::Edition2024);
        assert!(parsed.errors().is_empty(), "{source}");
        let function = parsed.tree().syntax().descendants().find_map(ast::Fn::cast);
        assert!(function.is_some(), "{source}");
        if let Some(function) = function {
            let edits = super::check(&function).map(|site| site.edits);
            assert!(edits.is_some(), "{source}");
            if let Some(edits) = edits {
                let insertion = edits.last();
                assert!(
                    insertion.is_some_and(|edit| edit.replacement == " where T: Copy"),
                    "{source}"
                );
                if let Some(insertion) = insertion {
                    let offset: usize = insertion.range.start().into();
                    assert_eq!(&source[..offset], prefix);
                }
            }
        }
    }
}

#[test]
fn excludes_unbounded_nonfunctions_foreign_and_derived_items() {
    let source = r#"
        struct Container<T: Clone>(T);
        extern "C" { fn foreign<T: Clone>(); }
        #[automatically_derived]
        impl Derived {
            fn generated<T: Clone>() {}
        }
        fn plain<T>() {}
        fn where_only<T>() where T: Clone {}
    "#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let found: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(|function| super::check(&function).map(|site| site.candidate))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert!(found.is_empty());
}

#[test]
fn preserves_parameter_defaults_when_removing_bounds() {
    let source = "fn defaulted<T: Clone = u32>() {}";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let function = function(source, "defaulted");
    assert!(function.is_some());
    if let Some(function) = function {
        let edits = super::check(&function).map(|site| site.edits);
        assert!(edits.is_some());
        if let Some(edits) = edits {
            let removal = edits.first();
            assert!(removal.is_some_and(|edit| {
                parsed.tree().syntax().text().slice(edit.range).to_string() == ": Clone"
            }));
        }
    }
}
