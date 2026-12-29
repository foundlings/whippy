use crate::unused_must_use::{self, StatementValue};
use ra_ap_syntax::{AstNode, Edition, SourceFile, TextRange};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn lowers_expression_statements_and_requires_must_use_evidence() {
    let source = SourceFile::parse(
        "fn f() { marked(); let _ = marked(); }",
        Edition::Edition2024,
    )
    .tree();
    let values = source
        .syntax()
        .descendants()
        .filter_map(|node| StatementValue::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(values.len(), 1);
    let Some(site) = values.first().copied() else {
        return;
    };
    let facts: Facts = unused_must_use::questions(site)
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        })
        .collect();
    assert_eq!(unused_must_use::check(site, &facts).count(), 2);
    let function_only = unused_must_use::questions(site)
        .filter(|ask| ask.want == whippy_evidence::Want::MustUseFunction)
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        })
        .collect();
    assert_eq!(unused_must_use::check(site, &function_only).count(), 1);
    assert_eq!(unused_must_use::check(site, &Facts::default()).count(), 0);
    assert_eq!(site.range, TextRange::new(9.into(), 17.into()));
}
