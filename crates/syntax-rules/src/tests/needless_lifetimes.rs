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
        assert!(matches!(
            check(implementation.syntax()),
            Some(super::Elision::Impl(_))
        ));
        if let Some(super::Elision::Impl(elision)) = check(implementation.syntax()) {
            assert_eq!(
                file.syntax()
                    .text()
                    .slice(elision.candidate.range)
                    .to_string(),
                "'entry"
            );
            assert_eq!(
                file.syntax().text().slice(elision.reference).to_string(),
                "'entry"
            );
        }
    }
}

#[test]
fn detects_lifetime_with_const_parameter_and_lifetime_only_impl() {
    for source in [
        "trait OnlyLifetime {} impl<'only> OnlyLifetime for &'only i64 {}",
        "trait WithConst {} impl<'entry, const N: usize> WithConst for &'entry [u8; N] {}",
    ] {
        let file = SourceFile::parse(source, Edition::Edition2024);
        assert!(file.errors().is_empty(), "{source}");
        let implementation = file.tree().syntax().descendants().find_map(ast::Impl::cast);
        assert!(implementation.is_some(), "{source}");
        if let Some(implementation) = implementation {
            assert!(
                matches!(
                    check(implementation.syntax()),
                    Some(super::Elision::Impl(_))
                ),
                "{source}"
            );
            if let Some(super::Elision::Impl(elision)) = check(implementation.syntax()) {
                let expected = if source.contains("const N") {
                    "'entry, "
                } else {
                    "<'only>"
                };
                assert_eq!(
                    file.tree()
                        .syntax()
                        .text()
                        .slice(elision.generic_edit)
                        .to_string(),
                    expected,
                    "{source}"
                );
            }
        }
    }
}

#[test]
fn retains_impl_lifetime_when_it_has_other_written_uses() {
    for source in [
        "trait Coupled<'out> {} impl<'entry, T> Coupled<'entry> for &'entry T {}",
        "trait Bounded {} impl<'entry, T> Bounded for &'entry T where T: 'entry {}",
        "trait MethodUse { fn retain(&self); } impl<'entry> MethodUse for &'entry u8 { fn retain(&self) { let _: &'entry u8 = self; } }",
        "trait Nested {} impl<'entry, T> Nested for &'entry Box<&'entry T> {}",
        "impl<'entry, T> Wrapper<&'entry T> { fn retain(&self) {} }",
    ] {
        let file = SourceFile::parse(source, Edition::Edition2024);
        assert!(file.errors().is_empty(), "{source}");
        let implementation = file.tree().syntax().descendants().find_map(ast::Impl::cast);
        assert!(implementation.is_some(), "{source}");
        if let Some(implementation) = implementation {
            assert!(check(implementation.syntax()).is_none(), "{source}");
        }
    }
}
