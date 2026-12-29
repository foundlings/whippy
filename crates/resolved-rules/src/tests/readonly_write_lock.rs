use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn distinguishes_read_only_and_mutating_write_guards() {
    let parsed = SourceFile::parse(
        "use std::sync::RwLock; fn f(lock: &RwLock<u8>) { let guard = lock.write().unwrap(); let _ = *guard; } fn g(lock: &RwLock<u8>) { let mut guard = lock.write().unwrap(); *guard += 1; }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let facts: Facts = sites
        .iter()
        .map(|site| Fact {
            ask: site.question(),
            answer: Answer::Type(Type::Adt {
                origin: Origin::Builtin,
                path: "sync::RwLock".into(),
                arguments: vec![Type::Integer("u8".into())],
            }),
            provenance: Provenance::Source,
        })
        .collect();
    assert_eq!(
        sites
            .iter()
            .filter(|site| super::Site::check(site, &facts).is_some())
            .count(),
        1
    );
    assert!(
        sites
            .iter()
            .all(|site| super::Site::check(site, &Facts::default()).is_none())
    );
}
