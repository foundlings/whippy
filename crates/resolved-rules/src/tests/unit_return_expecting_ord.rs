use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn sort_key_closure_requires_unit_evidence() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { values.sort_by_key(|_| side_effect()); values.sort(); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("sort key closure missing")?;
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
