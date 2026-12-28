use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn counter_needs_local_zero_initializer() {
    let source = SourceFile::parse(
        "fn f(xs: &[u8]) { let mut count = 0; for _ in xs { count += 1; } for x in xs { let _ = x; } }",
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
