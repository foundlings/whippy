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
        #[cfg_attr(all(), must_use, deprecated)] fn cfg_first() {}
        #[cfg_attr(all(), deprecated, doc = "note", must_use)] fn cfg_last() -> () {}
        #[cfg_attr(any(), must_use)] fn inactive() {}
        #[cfg_attr(all(), doc = "must_use")] fn text_only() {}
        #[cfg_attr(all(), must_use)] fn cfg_value() -> u8 { 0 }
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
    assert_eq!(findings, 6);
}
