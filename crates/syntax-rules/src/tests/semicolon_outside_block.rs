use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn found(source: &str) -> usize {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node))
        .count()
}

#[test]
fn only_plain_and_unsafe_statement_blocks() {
    assert_eq!(
        found("fn f() { { work(); } unsafe { work(); } work(); }"),
        2
    );
    assert_eq!(found("fn f() { { work(); }; { work(); } }"), 0);
    assert_eq!(
        found("fn f() { if ready() { work(); } let x = { work(); }; }"),
        0
    );
    assert_eq!(found("fn f() { { let x = work(); } { work(); x } }"), 0);
}
