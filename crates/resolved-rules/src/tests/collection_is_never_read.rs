use super::{LINT, Site};
use crate::ask;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_only_mutable_simple_bindings() {
    let source = SourceFile::parse(
        "fn run() { let mut values = Vec::<i32>::new(); let values = Vec::<i32>::new(); let (mut other,) = (Vec::<i32>::new(),); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::LetStmt::cast(node).and_then(|statement| Site::lower(&statement)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
}

#[test]
fn emits_only_with_positive_semantic_evidence() {
    let source = SourceFile::parse(
        "fn run() { let mut values = Vec::<i32>::new(); values.push(1); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::LetStmt::cast(node).and_then(|statement| Site::lower(&statement)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    for site in sites {
        assert!(site.check(&Facts::default()).is_none());
        let facts: Facts = [Fact {
            ask: ask(site.range, Want::CollectionWriteOnly),
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        let candidate = site.check(&facts);
        assert!(
            matches!(candidate, Some(Candidate { lint, range, message }) if lint.name == LINT.name && range == site.range && message == "collection is never read")
        );
    }
}

#[test]
fn lowers_immutable_literal_vector_query_sites() {
    let source = SourceFile::parse(
        "fn run() { let values = vec![1, 2, 3]; values.is_empty(); let scalar = 42; let other = make(); other.is_empty(); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::LetStmt::cast(node).and_then(|statement| Site::lower(&statement)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    assert_eq!(
        sites.first().map(|site| site.ask().want),
        Some(Want::CollectionWriteOnly)
    );
}

#[test]
fn keeps_mutable_option_insert_site_and_semantic_evidence_gate() {
    let source = SourceFile::parse(
        "fn run() { let mut value = Some(1); value.insert(2); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::LetStmt::cast(node).and_then(|statement| Site::lower(&statement)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    assert!(
        sites
            .iter()
            .all(|site| site.check(&Facts::default()).is_none())
    );
}
