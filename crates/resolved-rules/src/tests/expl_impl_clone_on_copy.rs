use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Span};

#[test]
fn a_clone_method_is_a_candidate_with_type_declaration_evidence() {
    let source = SourceFile::parse(
        "struct Sample; impl Clone for Sample { fn clone(&self) -> Self { *self } }
         impl Other for Sample { fn clone(&self) -> Self { *self } }",
        Edition::Edition2024,
    )
    .tree();
    let implementations = source
        .syntax()
        .descendants()
        .filter_map(super::Implementation::lower)
        .collect::<Vec<_>>();
    assert_eq!(implementations.len(), 2);
    let implementation = &implementations[0];
    let ask = implementation.ask();
    let facts = Facts::from_iter([Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Spans(vec![Span { start: 0, end: 13 }]),
    }]);
    let finding = implementation.check(&facts);
    let Some(finding) = finding else {
        assert!(finding.is_some());
        return;
    };
    assert_eq!(finding.declaration, ra_ap_syntax::TextRange::new(0.into(), 13.into()));
    assert_eq!(
        source.syntax().text().slice(finding.candidate.range).to_string(),
        "impl Clone for Sample { fn clone(&self) -> Self { *self } }"
    );
}
