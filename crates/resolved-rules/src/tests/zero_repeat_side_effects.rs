use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_zero_repeat_calls_and_keeps_quiet_expressions() {
    let parsed = SourceFile::parse(
        "fn f() { let _ = [make(); 0]; let _ = [7; 0]; let _ = [make(); 1]; [make(); 0]; let mut value = [0; 0]; value = [make(); 0]; let _ = wrap([make(); 0]); let _ = [|| 3; 0]; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 5);
    assert_eq!(
        sites
            .first()
            .map(|site| tree.syntax().text().slice(site.range).to_string()),
        Some("let _ = [make(); 0];".to_owned())
    );
}


#[test]
fn reports_standard_vec_repeats_at_the_containing_statement_start() {
    let parsed = SourceFile::parse(
        "fn f() { let created = (vec![make(); 0]); let mut assigned = vec![0; 1]; assigned = ((vec![make(); 0])); drop((vec![make(); 0])); (vec![make(); 0]); let _ = vec![make(); 0usize]; let _ = vec![make(); 1]; let _ = vec![make(); COUNT]; let _ = vec![make(); 0 + 0]; let _ = vec![make(), 0]; let _ = vec![7; 0]; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 5);
    let snippets: Vec<_> = sites
        .iter()
        .map(|site| tree.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(
        snippets,
        [
            "let created = (vec![make(); 0]);",
            "assigned = ((vec![make(); 0]))",
            "vec![make(); 0]",
            "vec![make(); 0]",
            "let _ = vec![make(); 0usize];",
        ]
    );
}
