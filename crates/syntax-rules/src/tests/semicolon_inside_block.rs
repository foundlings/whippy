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
fn only_discarded_plain_and_unsafe_tails() {
    assert_eq!(found("fn f() { { work() }; unsafe { work() }; }"), 2);
    assert_eq!(found("fn f() { { work(); }; ({ work() }); { work() } }"), 0);
    assert_eq!(
        found("fn f() { async { work() }; try { edge()? }; const { 2 }; }"),
        0
    );
    assert_eq!(found("fn f() { let x = { work() }; }"), 0);
}
