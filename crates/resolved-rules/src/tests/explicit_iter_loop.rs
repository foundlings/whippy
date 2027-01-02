use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::Facts;

#[test]
fn direct_calls_in_for_iterables_are_candidates_pending_typed_proof() {
    let source = SourceFile::parse(
        "fn run(values: Vec<u8>) { for value in values.iter() { let _ = value; } values.iter(); for value in values.iter_mut() { let _ = value; } }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::ForExpr::cast)
        .filter_map(super::Site::lower)
        .collect();
    assert_eq!(sites.len(), 2);
    assert!(
        sites
            .iter()
            .all(|site| site.check(&Facts::default(), None, None).is_none())
    );
}

#[test]
fn rejects_chains_and_calls_outside_the_for_iterable() {
    let source = SourceFile::parse(
        "fn run(values: Vec<u8>) { for value in values.iter().map(|value| value) { let _ = value; } values.iter(); }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::ForExpr::cast)
        .filter_map(super::Site::lower)
        .collect();
    assert!(sites.is_empty());
}

#[test]
fn the_rule_is_opt_in_via_pedantic() {
    assert_eq!(super::LINT.groups, &["clippy::pedantic"]);
    assert_eq!(super::LINT.default, whippy_levels::Level::Allow);
}

#[test]
fn borrowed_container_edits_require_worker_evidence_and_preserve_comments() {
    use whippy_evidence::{Answer, Fact, Provenance, ReceiverAdjustment};
    let source = SourceFile::parse(
        "fn f(){ for _ in v.iter() {} for _ in v /* keep */.iter() {} }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::ForExpr::cast)
        .filter_map(super::Site::lower)
        .collect();
    assert_eq!(sites.len(), 2);
    for (index, site) in sites.iter().enumerate() {
        for (adjustment, expected) in [
            (ReceiverAdjustment::None, "v"),
            (ReceiverAdjustment::Borrow, "&v"),
            (ReceiverAdjustment::BorrowMut, "&mut v"),
        ] {
            let facts: Facts = [Fact {
                ask: site.question(None, None),
                provenance: Provenance::Source,
                answer: Answer::ReceiverAdjustment(Some(adjustment)),
            }]
            .into_iter()
            .collect();
            let result = site.check(&facts, None, None);
            assert!(result.is_some());
            assert_eq!(
                result
                    .and_then(|(_, edit)| edit)
                    .map(|edit| edit.replacement)
                    .as_deref(),
                (index == 0).then_some(expected)
            );
        }
    }
}
