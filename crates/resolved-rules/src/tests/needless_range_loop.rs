use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_range_index_and_keeps_direct_iteration_quiet() {
    let source = SourceFile::parse(
        "fn f(xs: &[u8]) { for i in 0..xs.len() { let _ = xs[i]; } for x in xs { let _ = x; } }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}
