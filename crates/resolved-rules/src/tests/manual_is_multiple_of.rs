use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(x: u32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .any(|binary| Site::lower(&binary).is_some())
}

#[test]
fn matches_remainder_compared_with_zero() {
    assert!(lowers("x % 4 == 0"));
    assert!(lowers("x % 4 != 0"));
    assert!(lowers("x % 4 > 0"));
    assert!(lowers("0 < x % 4"));
    assert!(!lowers("0 > x % 4"));
    assert!(!lowers("x % 4 == 1"));
    assert!(!lowers("x % 0 == 0"));
}

#[test]
fn follows_the_written_type_and_msrv_guards() {
    let old_msrv = "#[clippy::msrv = \"1.86\"] fn f(x: u64) { let _ = x % 4 == 0; }";
    let old = SourceFile::parse(old_msrv, Edition::Edition2024);
    assert!(
        !old.tree()
            .syntax()
            .descendants()
            .filter_map(ast::BinExpr::cast)
            .any(|binary| Site::lower(&binary).is_some())
    );

    let uncertain = "fn f() { let cl = |a, b| a % b == 0; let _ = cl(1u64, 2u64); }";
    let parsed = SourceFile::parse(uncertain, Edition::Edition2024);
    assert!(
        !parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(ast::BinExpr::cast)
            .any(|binary| Site::lower(&binary).is_some())
    );
}
