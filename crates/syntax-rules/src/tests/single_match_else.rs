use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

#[test]
fn preserves_comments_and_skips_single_expression_fallbacks() {
    let parsed = SourceFile::parse(
        "fn f() {
        match x { 1 => call(), _ => { call(); call(); } }
        match x { 1 => call(), _ => { /* preserved */ } }
        match x { 1 => call(), _ => { call(); } }
        match x { 1 => call(), _ => {} }
    }",
        Edition::Edition2024,
    );
    let count = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| crate::single_match::TwoArms::lower(&node))
        .filter_map(|site| super::check(&site, &Facts::default()))
        .count();
    assert_eq!(count, 2);
}
