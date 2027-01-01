use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

#[test]
fn lowers_written_scalar_assignments_and_preserves_branch_work() {
    let tree = SourceFile::parse(
        "fn f(flag: bool) { let mut value = 0; if flag { touch(); value = 4; } else { value = 8; } } fn touch() {}",
        Edition::Edition2021,
    )
    .tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    let site = sites.first();
    assert!(site.is_some_and(|site| {
        let text = site.edit.replacement.as_str();
        text.contains("if flag")
            && text.contains("..; 4")
            && text.contains("else { 8 }")
            && site.check(&Facts::default()).is_none()
    }));
    assert!(site.is_some_and(|site| {
        let facts: Facts = [Fact {
            ask: site.ask(),
            answer: Answer::Type(Type::Integer("i32".to_owned())),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        site.check(&facts).is_some()
    }));
}

#[test]
fn accepts_macro_expressions_and_rejects_repeated_or_unknown_values() {
    let tree = SourceFile::parse(
        "macro_rules! choose { ($x:expr) => { $x }; } fn f(flag: bool) { let value; if choose!(flag) { value = choose!(3); } else { value = 4; } let mut repeated = 0; if flag { repeated = repeated + 1; } else { repeated = 2; } let mut custom = String::new(); if flag { custom = String::new(); } else { custom = String::new(); } }",
        Edition::Edition2021,
    )
    .tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(sites.first().is_some_and(|site| {
        site.edit.replacement.contains("choose!(flag)")
            && site.edit.replacement.contains("choose!(3)")
    }));
    assert!(
        sites
            .iter()
            .all(|site| site.check(&Facts::default()).is_none())
    );
}
