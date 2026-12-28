use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn checks_only_a_standard_result_with_unit_error() -> Result<(), &'static str> {
    let parsed = SourceFile::parse("pub fn bad() -> Result<u8, ()> { Ok(0) }", Edition::CURRENT);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = site
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: if ask.want == whippy_evidence::Want::ExportedFunction {
                Answer::Holds(true)
            } else {
                Answer::Listed(Some("result::Result".into()))
            },
        })
        .collect();
    assert!(site.check(&facts).is_some());
    let shadowed = site
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: if ask.want == whippy_evidence::Want::ExportedFunction {
                Answer::Holds(true)
            } else {
                Answer::Listed(Some("custom::Result".into()))
            },
        })
        .collect();
    assert!(site.check(&shadowed).is_none());
    Ok(())
}
