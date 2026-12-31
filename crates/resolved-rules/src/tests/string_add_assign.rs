use crate::string_add_assign::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn requires_a_direct_local_with_the_same_string_binding() {
    let source = SourceFile::parse(
        "fn f() { let mut target = String::new(); target = target + \"!\"; let source = String::new(); target = source + \"?\"; }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = source
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect();
    assert_eq!(sites.len(), 2);
    let Some(site) = sites.first() else {
        return;
    };
    let facts = Facts::from_iter(site.questions().map(|ask| Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }));
    assert!(site.check(&facts).is_some());
    let Some(different) = sites.get(1) else {
        return;
    };
    let facts = Facts::from_iter(different.questions().map(|ask| Fact {
        answer: if matches!(ask.want, Want::SameLocal(_)) {
            Answer::Holds(false)
        } else {
            Answer::Holds(true)
        },
        ask,
        provenance: Provenance::Source,
    }));
    assert!(different.check(&facts).is_none());
}
