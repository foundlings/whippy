use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};
#[test]
fn requires_a_standard_swap_resolution() {
    let tree = SourceFile::parse("use std::mem::swap; fn temp() -> u8 { 1 } fn f(mut x: u8) { swap(&mut temp(), &mut x); swap(&mut x, &mut x); }", Edition::Edition2021).tree();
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
