use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn found(source: &str, edition_2024: bool) -> usize {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node, edition_2024))
        .count()
}

#[test]
fn only_untyped_bindings_before_their_value() {
    assert_eq!(
        found("fn f(x: u8) -> u8 { let (mut y) = x + 1; (y) }", true),
        1
    );
    assert_eq!(
        found("fn f(x: u8) -> u8 { let y = x + 1; observe(y); y }", true),
        0
    );
    assert_eq!(found("fn f(x: u8) -> u8 { let y: u8 = x + 1; y }", true), 0);
    assert_eq!(
        found("fn f(x: u8) -> u8 { let y = x + 1; return y; }", true),
        0
    );
    assert_eq!(found("fn f(x: u8) -> u8 { let ref y = x + 1; y }", true), 0);
}

#[test]
fn edition_preserves_potential_temporary_borrows() {
    assert_eq!(
        found("fn f() { let x = cell.borrow().clone(); x }", false),
        0
    );
    assert_eq!(
        found("fn f() { let x = cell.borrow().clone(); x }", true),
        1
    );
}
