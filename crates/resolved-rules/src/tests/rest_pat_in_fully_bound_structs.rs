use crate::rest_pat_in_fully_bound_structs::check;
use crate::unnecessary_rest_pattern::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, RecordFields};

fn site(source: &str) -> Option<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

#[test]
fn reports_only_complete_struct_evidence() -> Result<(), &'static str> {
    let source = "struct Point { x: u8, y: u8 } fn check(p: Point) { let Point { x, y, .. } = p; }";
    let site = site(source).ok_or("missing record pattern")?;
    let ask = site.ask();
    let complete = [Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::RecordFields(RecordFields::CompleteStruct),
    }]
    .into_iter()
    .collect::<Facts>();
    assert!(check(&site, &complete).is_some());

    let incomplete = [Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::RecordFields(RecordFields::CompleteOther),
    }]
    .into_iter()
    .collect::<Facts>();
    assert!(check(&site, &incomplete).is_none());
    Ok(())
}
