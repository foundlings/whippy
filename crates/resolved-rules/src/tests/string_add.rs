use crate::string_add::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, StringFact, Want};

#[test]
fn tracks_string_addition_and_direct_self_assignment_separately() {
    let source = SourceFile::parse(
        "fn f() { let mut value = String::new(); value = value + \"!\"; let _ = String::new() + \"?\"; }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = source
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 2);
    let Some(assigned) = sites.first() else {
        return;
    };
    let Some(standalone) = sites.get(1) else {
        return;
    };
    let facts = Facts::from_iter(assigned.questions().map(|ask| Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }));
    assert!(assigned.is_self_assignment(&facts));
    assert!(!standalone.is_self_assignment(&facts));
    assert!(assigned.check(&facts).is_some());
    assert!(matches!(
        assigned.questions().next().map(|ask| ask.want),
        Some(Want::StringFact(StringFact::OwnedString))
    ));
}
