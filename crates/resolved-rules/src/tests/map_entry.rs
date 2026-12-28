use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn requires_one_matching_insert_on_the_miss_branch() {
    let source = SourceFile::parse(
        "fn run(map: &mut HashMap<i32, i32>, key: i32) { if !map.contains_key(&key) { map.insert(key, 1); } if !map.contains_key(&key) { let value = 2; map.insert(key, value); } }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::IfExpr::cast(node).and_then(|branch| Site::lower(&branch)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
}
