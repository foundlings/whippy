use super::lower;
use whippy_evidence::Facts;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn found(source: &str, edition_2024: bool) -> usize {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node, edition_2024)?.check(&Facts::default()))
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

#[test]
fn a_macro_initializer_requires_evidence_about_its_expansion() {
    assert_eq!(found("fn f() { let result = vec![1]; result }", true), 0);
    assert_eq!(
        found("fn f() { let result = (external!{}); result }", true),
        0
    );
    assert_eq!(found("fn f() { let result = Vec::new(); result }", true), 1);
}
