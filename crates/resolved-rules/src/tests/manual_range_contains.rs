use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(x: i32, y: i32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .find(|binary| {
            binary.op_kind()
                == Some(ra_ap_syntax::ast::BinaryOp::LogicOp(
                    ra_ap_syntax::ast::LogicOp::And,
                ))
        })
        .and_then(|binary| Some((binary.lhs()?, binary.rhs()?, binary.syntax().text_range())))
        .is_some_and(|(left, right, range)| Site::lower(left, right, range, true).is_some())
}

#[test]
fn requires_ordered_bounds_on_the_same_value() {
    assert!(lowers("x >= 1 && x < 9"));
    assert!(!lowers("x >= 9 && x < 1"));
    assert!(!lowers("x >= 1 && y < 9"));
}
