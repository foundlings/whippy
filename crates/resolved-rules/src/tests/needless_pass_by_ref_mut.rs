use super::{LINT, NeedlessMutableVecReference, check};
use ra_ap_syntax::TextRange;
use whippy_evidence::{Answer, Ask, Fact, Facts, Provenance, Span, Want};

#[test]
fn requires_positive_parameter_use_evidence() {
    let site = NeedlessMutableVecReference {
        range: TextRange::new(0.into(), 20.into()),
        binding: TextRange::new(8.into(), 14.into()),
    };
    let facts = Facts::from_iter([Fact {
        ask: Ask {
            span: Span { start: 8, end: 14 },
            want: Want::NeedlessMutableVecReference,
        },
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]);
    assert_eq!(
        check(site, &facts).map(|candidate| candidate.lint.name),
        Some(LINT.name)
    );
    assert!(check(site, &Facts::default()).is_none());
}

#[test]
fn raw_identifiers_preserve_underscore_exclusion() {
    use ra_ap_syntax::{AstNode, Edition, SourceFile};
    let tree = SourceFile::parse(
        "fn f(r#_ignored: &mut u32, r#value: &mut u32) {}",
        Edition::CURRENT,
    )
    .tree();
    let sites = tree
        .syntax()
        .descendants()
        .flat_map(|node| NeedlessMutableVecReference::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    assert_eq!(
        sites.first().map(|site| site.binding.start()),
        Some(27.into())
    );
}
