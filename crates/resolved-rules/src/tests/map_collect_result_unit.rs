use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn only_map_collect_chains_ask_for_result_unit() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { values.map(f).collect::<Result<(), E>>(); values.collect::<Result<(), E>>(); }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    let [site] = sites.as_slice() else {
        return Err("expected one map collect chain");
    };
    assert_eq!(site.ask().want, Want::ResultUnit);
    assert!(site.check(&Facts::default()).is_none());
    let ask = site.ask();
    let facts = [Fact {
        ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
