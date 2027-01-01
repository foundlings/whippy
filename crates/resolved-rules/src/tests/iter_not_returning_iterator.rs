use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn lowers_iterator_methods_to_signatures_and_checks_worker_evidence() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "struct Group; impl Group { fn iter(&self) -> String { String::new() } fn iter_mut(&mut self) -> Vec<u8> { Vec::new() } } trait Walk { type Items; fn iter(&self) -> Self::Items; }",
        Edition::Edition2024,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(|method| super::Site::lower(method.syntax()))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    for site in sites {
        let fact = Fact {
            ask: site.ask(),
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        };
        assert!(site.check(&Facts::from_iter([fact])).is_some());
    }
    Ok(())
}

#[test]
fn rejects_missing_and_negative_evidence() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "struct Group; impl Group { fn iter(&self) -> String { String::new() } }",
        Edition::Edition2024,
    )
    .tree();
    let method = source
        .syntax()
        .descendants()
        .find_map(ast::Fn::cast)
        .ok_or("control contains method")?;
    let site = super::Site::lower(method.syntax()).ok_or("method is an iter site")?;
    let fact = Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(false),
    };
    assert!(site.check(&Facts::from_iter([fact])).is_none());
    assert!(site.check(&Facts::default()).is_none());
    Ok(())
}
