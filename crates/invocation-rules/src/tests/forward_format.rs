use crate::forward_format::replacement;
use ra_ap_syntax::{Edition, ast};

fn replace(text: &str) -> Option<String> {
    let parsed = ast::Expr::parse(text, Edition::CURRENT);
    let ast::Expr::MacroExpr(expression) = parsed.tree() else {
        return None;
    };
    replacement(&expression.macro_call()?.token_tree()?)
}

#[test]
fn accepts_only_plain_empty_display_of_a_bare_call() {
    assert_eq!(
        replace(r#"format!("{}", text())"#),
        Some("text().to_string()".to_owned())
    );
    assert_eq!(replace(r#"format!("x{}", text())"#), None);
    assert_eq!(replace(r#"format!("{:?}", text())"#), None);
    assert_eq!(replace(r#"format!("{}", text(1))"#), None);
    assert_eq!(replace(r#"format!("{}", object.text())"#), None);
}
