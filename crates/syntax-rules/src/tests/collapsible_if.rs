use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn found(source: &str, chains: bool) -> usize {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node, chains))
        .count()
}

#[test]
fn let_conditions_join_only_with_let_chains() {
    let nested = "fn f() { if let Some(x) = y { if x { run(); } } }";
    assert_eq!(found(nested, true), 1);
    assert_eq!(found(nested, false), 0);
    assert_eq!(found("fn f() { if a { if b { run(); } } }", false), 1);
    assert_eq!(found("fn f() { if a { if b { run(); } run(); } }", true), 0);
}
