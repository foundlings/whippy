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


#[test]
fn array_lengths_require_a_written_identifier_and_keep_replacement_context() {
    let source = "struct Direct { value: [u8; match 4 { n => n + 1 }] } struct Block { value: [u8; { match 4 { n => n + 1 } }] } struct Guarded { value: [u8; match 4 { n if n > 0 => n + 1, _ => 1 }] }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let sites = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::SingleBinding::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(sites.iter().all(super::SingleBinding::is_array_length));
    assert!(sites.iter().all(|site| {
        site.question()
            .is_some_and(|ask| ask.want == whippy_evidence::Want::WrittenIdentifierBinding)
    }));
    let edits = sites
        .iter()
        .filter_map(super::SingleBinding::array_length_edit)
        .map(|(_, replacement)| replacement.to_owned())
        .collect::<Vec<_>>();
    assert_eq!(edits, ["{\nlet n = 4;\nn + 1\n}", "let n = 4;\nn + 1"]);
}
