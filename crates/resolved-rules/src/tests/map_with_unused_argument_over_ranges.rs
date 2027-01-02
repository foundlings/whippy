use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn keeps_literal_controls_and_reports_dynamic_upper_bounds_with_three_edits() {
    let parsed = SourceFile::parse(
        "fn work() {} fn f() { let upper = 8; let _ = (0..10).map(|_| 1); let _ = (0..upper).map(|item| work()); let _ = (0..limit()).map(|_| work()); let _ = (2..=limit()).map(|_| work()); let _ = (0..bound!(4)).map(|_| work()); let _ = (0..upper).map(|item| item); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let calls: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter(|call| call.name_ref().is_some_and(|name| name.text() == "map"))
        .collect();
    let findings: Vec<_> = calls
        .iter()
        .filter_map(|call| super::lower(call, || true))
        .collect();
    assert_eq!(findings.len(), 5);
    assert_eq!(
        findings
            .iter()
            .filter(|(_, edits)| edits.len() == 3)
            .count(),
        4
    );
}
