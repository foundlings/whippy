use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_zero_repeat_calls_and_keeps_quiet_expressions() {
    let parsed = SourceFile::parse(
        "fn f() { let _ = [make(); 0]; let _ = [7; 0]; let _ = [make(); 1]; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    assert_eq!(
        sites
            .first()
            .map(|site| tree.syntax().text().slice(site.range).to_string()),
        Some("let _ = [make(); 0];".to_owned())
    );
}
