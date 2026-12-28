use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn reconstructed_values_wait_for_matching_types() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f() {
        let _ = match x { Some(n) => Some(n), None => None };
        let _ = if let Some(n) = x { Some(n) } else { None };
        let _ = match x { Some(ref n) => Some(n), None => None };
        let _ = match x { Some(n) => Some(n + 1), None => None };
        let _ = match x { Some(n) => { touch(); Some(n) }, None => None };
    }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Rebuilt::lower(&node))
        .collect();
    let [matching, if_let] = sites.as_slice() else {
        return Err("expected two reconstructed values");
    };
    assert!(matching.check(&Facts::default()).is_none());
    assert!(if_let.check(&Facts::default()).is_none());
    assert_eq!(matching.question().want, Want::IdentityMatch);
    let facts = [Fact {
        ask: matching.question(),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(matching.check(&facts).is_some());
    Ok(())
}
