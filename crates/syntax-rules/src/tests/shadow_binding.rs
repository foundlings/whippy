use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn findings(source: &str) -> Vec<(std::ops::Range<usize>, String)> {
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let mut bindings = super::super::shadow_binding::Bindings::default();
    file.tree()
        .syntax()
        .descendants()
        .filter_map(|node| bindings.check(&node))
        .map(|(candidate, message)| (candidate.range.into(), message))
        .collect()
}

#[test]
fn detects_direct_some_pattern_bindings_against_prior_locals() {
    let source = "fn f() { let value = 1; match Some(2) { Some(value) => (), None => () } }";
    let matches = findings(source);
    assert_eq!(matches.len(), 1);
    assert_eq!(source.get(matches[0].0.clone()), Some("value"));
    assert_eq!(matches[0].1, "`value` shadows a previous, unrelated binding");
}

#[test]
fn does_not_leak_pattern_bindings_between_arms_or_statement_lists() {
    let source = "fn f() { match Some(2) { Some(value) => (), None => { let value = 1; } } }";
    assert!(findings(source).is_empty());
}

#[test]
fn ignores_an_enclosing_let_that_is_not_introduced_until_its_initializer_finishes() {
    let source = "fn f() { let value = if let Some(value) = Some(2) { value } else { 0 }; }";
    assert!(findings(source).is_empty());
}

#[test]
fn detects_array_binding_in_a_direct_let_initializer_closure() {
    let source = "fn f() { let value = 1; let result = |[value]: [i32; 1]| value; }";
    let matches = findings(source);
    assert_eq!(matches.len(), 1);
    assert_eq!(source.get(matches[0].0.clone()), Some("value"));
}
