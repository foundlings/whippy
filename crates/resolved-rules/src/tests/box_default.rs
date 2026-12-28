use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_resolved_evidence() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f() { let _: Box<u8> = Box::new(u8::default()); }",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = (Some(site.question()))
        .into_iter()
        .zip([Answer::Holds(true)])
        .map(|(ask, answer)| Fact {
            ask,
            provenance: Provenance::Source,
            answer,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
