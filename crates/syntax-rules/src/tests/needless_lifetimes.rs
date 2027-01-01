use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn finds_explicit_lifetime_on_direct_output_reference() {
    let file = SourceFile::parse(
        "fn pair<'a>(source: &'a [u8], _: bool) -> &'a [u8] { source }",
        Edition::Edition2024,
    )
    .tree();
    let function = file.syntax().descendants().find_map(ast::Fn::cast);
    assert!(function.is_some());
    if let Some(function) = function {
        let output = function.ret_type().and_then(|output| output.ty());
        assert!(output.is_some());
        if let Some(output) = output {
            assert_eq!(super::output_references(&output).len(), 1);
            assert!(!super::output_is_opaque(&output));
        }
        let inputs = super::inputs(&function, &std::collections::BTreeSet::new());
        assert!(inputs.is_some_and(|inputs| inputs.direct.len() == 1));
        assert!(check(function.syntax()).is_some());
    }
}

#[test]
fn borrowed_typed_receiver_needs_one_supported_method_version() {
    for (attrs, expected) in [
        ("", false),
        (r#"#[clippy::msrv = "1.80.99"]"#, false),
        (r#"#[clippy::msrv = "1.81"]"#, true),
        (r#"#[clippy::msrv = "1.100.0"]"#, true),
        (r#"#[clippy::msrv = "1.81.x"]"#, false),
        (r#"#[clippy::msrv = "1.81.0.1"]"#, false),
        (
            r#"#[clippy::msrv = "1.81"] #[clippy::msrv = "1.80"]"#,
            false,
        ),
    ] {
        let source = format!("trait T {{ {attrs} fn f<'a>(self: &'a Arc < Self >) -> &'a str; }}");
        let file = SourceFile::parse(&source, Edition::Edition2024);
        assert!(file.errors().is_empty());
        let function = file.tree().syntax().descendants().find_map(ast::Fn::cast);
        assert!(
            function.is_some_and(|item| check(item.syntax()).is_some() == expected),
            "{attrs}"
        );
    }
}

#[test]
fn detects_elidable_lifetime_on_borrowed_trait_impl_self_type() {
    let file = SourceFile::parse(
        "trait Eligible {} impl<'entry, T> Eligible for &'entry T where T: Sync {}",
        Edition::Edition2024,
    )
    .tree();
    let implementation = file.syntax().descendants().find_map(ast::Impl::cast);
    assert!(implementation.is_some());
    if let Some(implementation) = implementation {
        assert!(check(implementation.syntax()).is_some());
    }
}
