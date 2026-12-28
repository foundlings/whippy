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
fn tail_returns_stay_inside_their_own_body() {
    assert_eq!(
        found(
            "fn f() { let _ = || return 1; fn inner() { return; } log(); }",
            true
        ),
        2
    );
    assert_eq!(
        found(
            "fn f() { let _ = async { return 1; }; loop { return; } }",
            true
        ),
        1
    );
    assert_eq!(
        found(
            "fn f() { match x { 0 => return, _ => { log(); return; } } }",
            true
        ),
        2
    );
    assert_eq!(found("fn f() { if { return; } { log(); } }", true), 0);
    assert_eq!(found("fn f() { if ready() { return; } log(); }", true), 0);
    assert_eq!(
        found("fn f() { let Some(x) = value else { return; }; }", true),
        0
    );
}

#[test]
fn potentially_borrowed_receivers_are_excluded() {
    assert_eq!(found("fn f() { return cell.borrow().clone(); }", false), 0);
    assert_eq!(found("fn f() { return \"\".to_string(); }", false), 1);
    assert_eq!(found("fn f() { return cell.borrow().clone(); }", true), 0);
    assert_eq!(
        found("fn f(value: &u8) -> &u8 { return &*value; }", true),
        1
    );
}

#[test]
fn discarded_match_can_have_non_unit_arms() {
    assert_eq!(
        found(
            "fn f(x: bool) { match x { true => return, false => 2 }; }",
            true
        ),
        0
    );
}

#[test]
fn attributes_can_apply_to_the_return_expression() {
    assert_eq!(
        found(
            "fn f(n: u32) -> u32 { #[allow(unused)] return n + 2; }",
            true
        ),
        0
    );
}
