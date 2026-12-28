use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn requires_forwarding_one_binding_and_an_infallible_constructor()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "fn f() { let a = match x { W(ref mut v, ..) => { (v) } }; let b = match x { W(v) => v + 1 }; let c = match x { (v,) => v }; }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let sites = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Destructuring::lower(&node))
        .collect::<Vec<_>>();
    let [site] = sites.as_slice() else {
        return Err("expected one tuple constructor".into());
    };
    let ask = site.question();
    assert_eq!(ask.want, Want::InfallibleTuplePattern);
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
        .ok_or("expected destructuring diagnostic")?;
    assert_eq!(
        source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end())),
        Some("let a = match x { W(ref mut v, ..) => { (v) } };")
    );
    Ok(())
}
