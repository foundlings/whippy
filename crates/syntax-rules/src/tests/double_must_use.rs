use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_written_syntax() {
    let source = r#"
        use std::ops::ControlFlow;
        #[must_use] fn result() -> Result<(), ()> { Ok(()) }
        #[must_use] fn compound() -> [Result<(), ()>; 1] { [Ok(())] }
        #[must_use] fn vacant() -> [Result<(), ()>; 0] { [] }
        #[must_use = "read it"] fn reason() -> Result<(), ()> { Ok(()) }
        #[must_use] fn ordinary() -> u8 { 0 }
        #[must_use] fn infallible() -> Result<(), !> { Ok(()) }
        #[must_use] struct Token;
        #[must_use] fn reference() -> Token { Token }
        #[cfg_attr(all(), must_use, deprecated)] fn active_first() -> Result<(), ()> { Ok(()) }
        #[cfg_attr(all(), deprecated, must_use)] fn active_last() -> Result<(), ()> { Ok(()) }
        #[must_use] fn control_flow() -> ControlFlow<std::convert::Infallible, Token> { loop {} }
        #[must_use] fn control_flow_default() -> ControlFlow<std::convert::Infallible> { loop {} }
        #[must_use] fn control_flow_ordinary() -> ControlFlow<std::convert::Infallible, u8> { loop {} }
        "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut types = crate::method_types::WrittenTypes::default();
    for node in tree.syntax().descendants() {
        types.observe(&node);
    }
    let findings = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(|function| check(&function, function.syntax(), None, &types))
        .count();
    assert_eq!(findings, 6);
}
