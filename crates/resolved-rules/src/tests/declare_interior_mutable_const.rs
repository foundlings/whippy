use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_a_resolved_standard_interior_mutable_type() -> Result<(), &'static str> {
    let parsed = SourceFile::parse("const VALUE: Cell<u8> = Cell::new(0);", Edition::CURRENT);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing const")?;
    assert!(site.check(&Facts::default()).is_none());
    let fact = site
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Listed(Some("cell::Cell".into())),
        })
        .collect();
    assert!(site.check(&fact).is_some());
    Ok(())
}
