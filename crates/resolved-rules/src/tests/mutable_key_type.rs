use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_resolved_collection_and_interior_mutable_key() -> Result<(), &'static str> {
    let parsed = SourceFile::parse("fn f(_: HashMap<Cell<u8>, u8>) {}", Edition::CURRENT);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .find_map(|ty| Site::lower(&ty))
        .ok_or("missing key site")?;
    assert!(site.check(&Facts::default()).is_none());
    let answers = ["collections::hash::map::HashMap", "cell::Cell"];
    let facts = site
        .questions()
        .zip(answers)
        .map(|(ask, path)| Fact {
            ask,
            answer: Answer::Listed(Some(path.into())),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
