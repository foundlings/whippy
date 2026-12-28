use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_semantic_evidence_at_the_written_site() -> Result<(), &'static str> {
    let text = "fn f() { let _ = p.add(n * size_of::<i32>()); let _ = p.add(n * length()); }";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let mut sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node));
    let site = sites.next().ok_or("expected a pointer site")?;
    assert!(sites.next().is_none());
    assert_eq!(
        tree.syntax().text().slice(site.range).to_string(),
        "n * size_of::<i32>()"
    );
    assert!(site.finding(&Facts::default()).is_none());
    let facts = [Fact {
        ask: site.question(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    assert_eq!(
        site.finding(&facts).map(|candidate| candidate.lint.name),
        Some(super::LINT.name)
    );
    Ok(())
}
