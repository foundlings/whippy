use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_adjacent_pushes_and_final_iteration() {
    let source = SourceFile::parse("fn f(it: impl Iterator<Item=i32>) { let mut v = it.collect::<Vec<_>>(); v.push(1); v.into_iter().map(|x| x).collect::<Vec<_>>(); }", Edition::Edition2024);
    let sites = source.tree().syntax().descendants().filter_map(|node| Site::lower(&node)).collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].edits.len(), 3);
}

#[test]
fn rejects_without_adjacent_mutation_or_iteration() {
    let source = SourceFile::parse("fn f(it: impl Iterator<Item=i32>) { let mut v = it.collect::<Vec<_>>(); v.len(); }", Edition::Edition2024);
    assert!(!source.tree().syntax().descendants().any(|node| Site::lower(&node).is_some()));
}
