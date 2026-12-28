use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(x: i32) {{ let _ = {expression}; }}");
    lowers_in_source(&source)
}

fn lowers_in_source(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .any(|binary| Site::lower(&binary).is_some())
}

#[test]
fn matches_equal_nonzero_remainder_bounds() {
    assert!(lowers("((x % 4) + 4) % 4"));
    assert!(!lowers("((x % 4) + 5) % 4"));
    assert!(!lowers("((x % 5) + 4) % 4"));
    assert!(!lowers_in_source(
        "fn f() { let x = 8; let _ = ((x % 4) + 4) % 4; }"
    ));
}
