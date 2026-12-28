use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn ignores_empty_statements_and_macro_definitions() {
    let parsed = SourceFile::parse(
        "fn p() { ; struct Early; let _ = 2; macro_rules! skip { () => {}; } struct Late; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let found: Vec<_> = candidates
        .iter()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(found, ["struct Late;"]);
}
