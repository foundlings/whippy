use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_written_syntax() {
    let source = r#"
        #[must_use] fn implicit() {}
        #[must_use] fn explicit() -> () {}
        #[must_use = "stop"] fn diverging() -> ! { loop {} }
        #[must_use] async fn async_unit() {}
        #[must_use] fn value() -> u8 { 0 }
        fn unmarked() {}
        "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(|function| check(&function))
        .count();
    assert_eq!(findings, 4);
}
