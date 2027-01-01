use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_all_written_midpoint_forms() {
    let source = r#"
        macro_rules! two { () => { 2 } }
        #[clippy::msrv = "1.85"] fn f(a: u32, x: f32, i: i32) {
            let _ = (a + 5) / 2;
            let _ = (a + 5) >> 1;
            let _ = (x + 5.0) / 2.0;
            let _ = (x + 10.0) * 0.5;
            let _ = 0.5 * (x + 10.0);
            let _ = 5 + (8 + 8) / 2 + 2;
            let _ = const { (8 + 8) / 2 };
            let _ = const { (8.0f64 + 8.) / 2. };
            let _ = (u32::default() + u32::default()) / 2;
            let _ = (two!() + two!()) / 2;
            let _ = (x + 1.0) / 2.0;
            let _ = (1.0 + x) / 2.0;
        }
        #[clippy::msrv = "1.87"] fn signed(i: i32) { let _ = (i + 10) / 2; }
    "#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .filter_map(|binary| Site::lower(&binary))
        .count();
    assert_eq!(sites, 13);
}
