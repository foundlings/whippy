use crate::unused_must_use::{self, StatementValue};
use ra_ap_syntax::{Edition, SourceFile, TextRange};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn lowers_expression_statements_and_requires_must_use_evidence() {
    let source = SourceFile::parse("fn f() { marked(); let _ = marked(); }", Edition::Edition2024).tree();
    let values = source
        .syntax()
        .descendants()
        .filter_map(|node| StatementValue::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(values.len(), 1);
    let Some(site) = values.first().copied() else {
        return;
    };
    let facts: Facts = std::iter::once(Fact {
        ask: unused_must_use::question(site),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    })
    .collect();
    assert!(unused_must_use::check(site, &facts).is_some());
    assert!(unused_must_use::check(site, &Facts::default()).is_none());
    assert_eq!(site.range, TextRange::new(9.into(), 17.into()));
}
