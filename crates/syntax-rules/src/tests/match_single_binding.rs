use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn anchors_let_bindings_and_assignments_and_rejects_additional_or_guarded_arms() {
    let source = "fn f() { let data = match x { (mut a, ref b) => (a, b) }; slot = match x { (a, b) => a }; match x { _ => () }; match x { y if ok => (), _ => () }; match x { Wrap(y) => () }; }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let sites = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::SingleBinding::lower(&node))
        .filter_map(|site| {
            let facts: Facts = site
                .question()
                .map(|ask| Fact {
                    ask,
                    answer: Answer::Holds(true),
                    provenance: Provenance::Source,
                })
                .into_iter()
                .collect();
            site.check(&facts)
        })
        .filter_map(|site| {
            source.get(usize::from(site.range.start())..usize::from(site.range.end()))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        sites,
        [
            "let data = match x { (mut a, ref b) => (a, b) };",
            "slot = match x { (a, b) => a }",
            "match x { _ => () }"
        ]
    );
}
