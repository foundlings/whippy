use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn recognizes_an_unused_map_key_and_value() {
    let source = SourceFile::parse(
        "fn run(map: &HashMap<i32, i32>) { for (_key, value) in map { let _ = value; } for (key, value) in map { let _ = (key, value); } }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::ForExpr::cast(node).and_then(|loop_| Site::lower(&loop_)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
}
