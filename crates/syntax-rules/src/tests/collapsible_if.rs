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

#[test]
fn grouping_and_trailing_comments_allow_a_join() {
    for body in ["((if b {}))", "(if b {});", "if b {} // trailing\n"] {
        assert_eq!(found(&format!("fn f() {{ if a {{ {body} }} }}"), false), 1);
    }
}

#[test]
fn leading_comments_attributes_and_blocks_prevent_a_join() {
    for body in [
        "/* leading */ (if b {})",
        "#[allow(unused)] if b {}",
        "{ if b {} }",
        "(if b {} else {})",
    ] {
        assert_eq!(found(&format!("fn f() {{ if a {{ {body} }} }}"), true), 0);
    }
}
