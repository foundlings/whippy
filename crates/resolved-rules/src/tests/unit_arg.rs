use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn call_arguments_need_unit_evidence() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { call({ side_effect(); }); call(()); call(value); }",
        Edition::Edition2024,
    )
    .tree();
    let mut values = super::LiteralResults::default();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .flat_map(|node| super::Site::lower(&node, &mut values))
        .collect();
    let [site] = sites.as_slice() else {
        return Err("expected the non-path block argument");
    };
    assert!(site.check(&Facts::default()).is_none());
    let ask = site.ask();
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
