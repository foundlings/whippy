use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn messages(source: &str) -> Vec<&'static str> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node))
        .map(|candidate| candidate.message)
        .collect()
}

#[test]
fn checks_own_loop_and_simple_branch_rewrites() {
    assert_eq!(
        messages("fn f() { loop { if ready() { continue; } } }"),
        ["this `continue` expression is redundant"]
    );
    assert_eq!(
        messages("fn f() { loop { if ready() {} else { continue; } work(); } }"),
        ["this `else` block is redundant"]
    );
    assert!(messages("fn f() { 'outer: loop { loop { continue 'outer; } } }").is_empty());
    assert_eq!(
        messages("fn f() { 'own: loop { work(); continue 'own; } }"),
        ["this `continue` expression is redundant"]
    );
}

#[test]
fn transfers_do_not_cross_an_effect_or_a_body_boundary() {
    assert!(messages("fn f() { loop { if ready() { continue; } work(); } }").is_empty());
    assert!(messages("fn f() { loop { let _ = || { continue; }; } }").is_empty());
    assert!(messages("fn f() { loop { fn other() { continue; } } }").is_empty());
}

#[test]
fn chooses_one_rewrite_and_respects_match_value_types() {
    assert_eq!(
        messages("fn f() { loop { if ready() { continue; } else { continue; } } }"),
        ["this `else` block is redundant"]
    );
    assert!(
        messages("fn f(x: bool) { loop { match x { true => continue, false => 2 }; } }").is_empty()
    );
}
