use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn reports_only_resolved_same_pointer_wrappers() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn nested(_: Box<Box<u8>>) {} fn plain(_: Box<u8>) {}",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .find_map(|ty| Site::lower(&ty))
        .ok_or("missing nested pointer")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = site
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: if ask.want == whippy_evidence::Want::WrittenTypeSized {
                Answer::Holds(true)
            } else {
                Answer::Listed(Some("boxed::Box".into()))
            },
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
