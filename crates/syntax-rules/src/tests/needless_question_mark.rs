use super::Wrapping;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn found(source: &str) -> usize {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Wrapping::lower(&node))
        .count()
}

#[test]
fn asks_in_own_return_position_only() {
    assert_eq!(found("fn f() { let _ = || Some(x?); Ok(y?) }"), 2);
    assert_eq!(
        found("fn f() { if ready() { return Some((x?)); } None }"),
        1
    );
    assert_eq!(found("fn f() { let _ = async { { Some(x?) } }; }"), 1);
    assert_eq!(found("fn f() { let x = Some(x?); x }"), 0);
    assert_eq!(found("fn f() { if ready() { Some(x?) } else { None } }"), 0);
    assert_eq!(
        found("fn f() { let _ = try { return Some(x?); }; None }"),
        0
    );
}
