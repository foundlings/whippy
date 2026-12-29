use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn lowers_candidate_conditions_and_skips_plain_inner_if_and_else() {
    let source = SourceFile::parse(
        "fn f(mut xs: Vec<i32>) { if xs.last().is_some_and(|x| *x > 0) { xs.pop().unwrap(); } if let Some(x) = xs.last() { if *x > 0 { xs.pop().unwrap(); } } if let Some(x) = xs.last() && *x > 0 { xs.pop().unwrap(); } if xs.last().map(|x| *x > 0).unwrap_or(false) { xs.pop().unwrap(); } let _ = if xs.last().is_some_and(|x| *x > 0) { xs.pop().unwrap() } else { 0 }; }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 4);
    assert!(
        sites
            .iter()
            .all(|site| site.ask().span.start < site.ask().span.end)
    );
}

#[test]
fn site_lowers_only_if_expressions() {
    let source = SourceFile::parse("fn f() { let _ = 1; }", Edition::Edition2024);
    let node = source
        .tree()
        .syntax()
        .descendants()
        .find(|node| ast::Literal::can_cast(node.kind()));
    assert!(node.is_some_and(|node| Site::lower(&node).is_none()));
}
