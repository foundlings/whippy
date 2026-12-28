use ra_ap_syntax::{AstNode, Edition, ast};
use crate::explicit_write::lower;

#[test]
fn direct_method_chain_must_use_write_fmt_and_unwrap() {
    let matches = |text| lower(ast::Expr::parse(text, Edition::CURRENT).tree().syntax()).is_some();
    assert!(matches(
        r#"stdout().write_fmt(format_args!("line")).unwrap()"#
    ));
    assert!(!matches(
        r#"stdout().write_fmt(format_args!("line")).expect("stdout")"#
    ));
    assert!(!matches(r#"stdout().write(b"line").unwrap()"#));
}
