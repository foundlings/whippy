use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn a_binding_needs_unit_evidence() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { let x = call(); let _: () = call(); }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    let [site] = sites.as_slice() else {
        return Err("expected only unannotated binding");
    };
    let ask = site.ask();
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
