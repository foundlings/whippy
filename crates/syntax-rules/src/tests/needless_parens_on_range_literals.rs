use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn distinguishes_start_and_end_literal_parentheses() {
    let parsed = SourceFile::parse(
        r#"fn check() {
        let _ = ((2))..=(5);
        let _ = (-2)..(-1);
        let _ = (1.5)..(4.);
        let _ = (1.5f32)..4.;
        let _ = ..('z');
        let _ = (end)..;
    }"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(spans, ["((2))", "(5)", "(4.)", "(1.5f32)", "('z')"]);
}
