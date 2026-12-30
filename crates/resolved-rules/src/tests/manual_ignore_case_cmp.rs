use super::LINT;
use whippy_evidence::{Answer, AsciiArgument, Fact, Provenance};
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn reports(expression: &str, lint: &whippy_levels::Lint<'_>) -> bool {
    let source = format!("fn probe() {{ let _ = {expression}; }}");
    let parsed = SourceFile::parse(&source, Edition::CURRENT);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .any(|site| {
            assert!(site.check(&Default::default()).is_none());
            let facts = site
                .questions()
                .map(|ask| Fact {
                    ask,
                    provenance: Provenance::Source,
                    answer: Answer::AsciiComparison(Some(AsciiArgument::Direct)),
                })
                .collect();
            site.check(&facts)
                .is_some_and(|(candidate, _)| candidate.lint.name == lint.name)
        })
}

#[test]
fn matches_same_ascii_conversion_and_leaves_other_comparisons_alone() {
    assert!(reports(
        "a.to_ascii_lowercase() == b.to_ascii_lowercase()",
        &LINT
    ));
    assert!(!reports(
        "a.to_ascii_lowercase() == b.to_ascii_uppercase()",
        &LINT
    ));
    assert!(!reports("a.to_lowercase() == b.to_lowercase()", &LINT));
}
