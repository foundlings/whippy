use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_written_syntax() {
    let source = r#"
        impl A {
            fn from_state(self) -> Self { self }
            fn into_value(&self) {}
            fn is_private(&self) {}
            fn to_mut(&self) {}
            fn to_shared(&mut self) {}
            fn as_(&self) {}
            fn from_static() {}
            fn as_explicit(self: &Self) {}
        }
        "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(|function| {
            check(
                &function,
                super::Context::Inherent(super::Ownership::Unknown),
            )
        })
        .count();
    assert_eq!(findings, 4);
}
