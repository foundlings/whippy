use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};
#[test]
fn requires_nonfinal_return_and_standard_result_err() {
    let tree = SourceFile::parse("fn f() -> Result<(), ()> { return Err(())?; Ok(()) } fn g() -> Result<(), ()> { return Err(())?; }", Edition::Edition2021).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node));
    assert!(site.is_some());
    let Some(site) = site else {
        return;
    };
    let facts: Facts = [Fact {
        ask: site.question(),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
}
