use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn asks_both_operands_and_requires_unit_evidence() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { let _ = left() == right(); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("comparison missing")?;
    let asks: Vec<_> = site.asks().collect();
    assert_eq!(asks.len(), 2);
    assert!(site.check(&Facts::default()).is_none());
    let facts = asks
        .into_iter()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
