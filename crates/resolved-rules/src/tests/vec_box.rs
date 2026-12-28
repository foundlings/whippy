use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_resolved_evidence() -> Result<(), &'static str> {
    let parsed = SourceFile::parse("fn f(_: Vec<Box<u8>>) {}", Edition::CURRENT);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .find_map(|ty| Site::lower(&ty))
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = site
        .questions(&[])
        .zip([
            Answer::Listed(Some("vec::Vec".into())),
            Answer::Listed(Some("boxed::Box".into())),
            Answer::Holds(true),
        ])
        .map(|(ask, answer)| Fact {
            ask,
            provenance: Provenance::Source,
            answer,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
