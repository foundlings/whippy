use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_resolved_evidence() -> Result<(), &'static str> {
    let parsed = SourceFile::parse("fn f(_: LinkedList<u8>) {}", Edition::CURRENT);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .find_map(|ty| Site::lower(&ty))
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = site
        .question(&[])
        .into_iter()
        .zip([Answer::Listed(Some(
            "collections::linked_list::LinkedList".into(),
        ))])
        .map(|(ask, answer)| Fact {
            ask,
            provenance: Provenance::Source,
            answer,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
