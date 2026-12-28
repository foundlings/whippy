use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn only_resolved_unit_variants_have_redundant_braces() -> Result<(), Box<dyn std::error::Error>> {
    let source = "fn f() { match x { E::A { .. } => (), E::B { value: _ } => () } }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let sites = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::BracedVariant::lower(&node))
        .collect::<Vec<_>>();
    let [site] = sites.as_slice() else {
        return Err("expected one empty braced pattern".into());
    };
    let ask = site.question();
    assert_eq!(ask.want, Want::UnitVariantPattern);
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    let candidate = site
        .check(&facts)
        .ok_or("expected resolved unit diagnostic")?;
    assert_eq!(
        source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end())),
        Some(" { .. }")
    );
    Ok(())
}
