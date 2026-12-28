use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Provenance};

#[test]
fn only_a_unit_receiver_is_reported() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { unit.hash(&mut h); other.hash(&mut h); }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    let [site, other] = sites.as_slice() else {
        return Err("expected two hash calls");
    };
    let ask = site.ask();
    let facts = [Fact {
        ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
    assert!(other.check(&facts).is_none());
    Ok(())
}
