use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn compares_same_standard_mutex_receiver_and_honors_edition_scope() {
    let parsed = SourceFile::parse(
        "use std::sync::Mutex; fn f(m: &Mutex<Result<u8, ()>>, other: &Mutex<()>) { if let Ok(_guard) = m.lock() {} else { m.lock(); } if let Ok(_guard) = m.lock() {} else { other.lock(); } }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node, Edition::Edition2021))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    let facts: Facts = sites
        .iter()
        .flat_map(|site| site.questions())
        .map(|ask| Fact {
            ask,
            answer: Answer::Type(Type::Adt {
                origin: Origin::Builtin,
                path: "sync::Mutex".into(),
                arguments: vec![Type::Other],
            }),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(
        sites
            .iter()
            .any(|site| super::Site::check(site, &facts).is_some())
    );
    assert!(
        sites
            .iter()
            .all(|site| super::Site::check(site, &Facts::default()).is_none())
    );
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(ast::IfExpr::cast)
            .filter_map(|branch| super::Site::lower(branch.syntax(), Edition::Edition2024))
            .count(),
        0
    );
}
