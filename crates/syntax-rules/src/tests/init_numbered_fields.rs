use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn ignores_updates_aliases_named_fields_and_reordered_calls() {
    let parsed = SourceFile::parse(
        "struct Point(u8, u8);
         type Position = Point;
         fn probe() {
             let _ = Point { 0: f(), 1: g() };
             let _ = Point { 1: 3, 0: 5 };
             let _ = Point { 1: f(), 0: g() };
             let _ = Position { 0: 4, 1: 8 };
             let _ = Point { 0: 3, ..old };
             let _ = Named { x: 5 };
         }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let found: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(found, ["Point { 0: f(), 1: g() }", "Point { 1: 3, 0: 5 }"]);
}
