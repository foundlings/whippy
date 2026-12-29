use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_parameter_passed_unchanged_recursively() {
    let parsed = SourceFile::parse(
        "fn f(n: usize, carried: usize) { if n > 0 { f(n - 1, carried); } }",
        Edition::Edition2024,
    );
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}

#[test]
fn skips_parameter_used_outside_recursion() {
    let parsed = SourceFile::parse(
        "fn f(n: usize, carried: usize) { let _ = carried; if n > 0 { f(n - 1, carried); } }",
        Edition::Edition2024,
    );
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .collect();
    assert!(found.is_empty());
}

#[test]
fn separates_shadowing_and_mutation_through_a_reference() {
    let parsed = SourceFile::parse(
        "fn relay<T>(value: T, relay: impl Fn(T)) { relay(value); }
         fn mutate(n: bool, value: &mut Box<(usize,)>) {
             if n { value.0 += 1; mutate(false, value); }
         }
         fn local(n: bool, mut value: (usize,)) {
             if n { value.0 += 1; local(false, value); }
         }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let source = parsed.tree();
    let names: Vec<_> = source
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .map(|finding| finding.range.start())
        .collect();
    let local = source.syntax().text().to_string().rfind("mut value");
    assert_eq!(
        names.iter().map(|p| usize::from(*p)).collect::<Vec<_>>(),
        local
            .map(|p| p + "mut ".len())
            .into_iter()
            .collect::<Vec<_>>()
    );
}
