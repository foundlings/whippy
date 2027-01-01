use crate::needless_for_each::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn lowered(source: &str) -> usize {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::MethodCallExpr::cast(node).and_then(|call| Site::lower(&call)))
        .count()
}

#[test]
fn direct_iterator_calls_only() {
    assert_eq!(
        lowered("fn check(v: Vec<i32>) { v.iter().for_each(|x| { let _ = x; }); }"),
        1
    );
    assert_eq!(
        lowered("fn check(v: Vec<i32>) { let _ = v.iter().for_each(|x| { let _ = x; }); }"),
        0
    );
    assert_eq!(
        lowered(
            "fn check(v: Vec<i32>) { match 1 { _ => v.iter().for_each(|x| { let _ = x; }) }; }"
        ),
        0
    );
    assert_eq!(
        lowered("fn check(v: Vec<i32>) { v.iter().chain(v.iter()).for_each(|x| { let _ = x; }); }"),
        0
    );
}
