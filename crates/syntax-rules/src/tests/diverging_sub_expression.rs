use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

#[test]
fn reports_visible_diverging_operands_only() {
    let parsed = SourceFile::parse(
        "fn f(value: bool) { value || return; value || true; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}

#[test]
fn collects_only_direct_short_circuit_call_operands_for_never_evidence() {
    let parsed = SourceFile::parse(
        "fn f(b: bool) { b || stop(); b && value.stop(); b || { stop() }; b || wrap(stop()); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(super::Site::lower)
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let facts: Facts = sites
        .iter()
        .flat_map(super::Site::questions)
        .map(|ask| Fact {
            ask,
            answer: Answer::Type(Type::Never),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(sites.iter().all(|site| site.check(&facts).is_some()));
    assert!(
        sites
            .iter()
            .all(|site| site.check(&Facts::default()).is_none())
    );
}
