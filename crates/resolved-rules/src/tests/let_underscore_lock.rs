use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn accepts_only_a_wildcard_binding_with_a_known_parking_guard() {
    let parsed = SourceFile::parse(
        "use parking_lot::Mutex; fn f() { let mutex = Mutex::new(()); let _ = mutex.lock(); let _guard = mutex.lock(); let _ = mutex; }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let source = parsed.tree().syntax().text().to_string();
    assert_eq!(
        sites.first().map(|site| usize::from(site.range.start())),
        source.find("let _ = mutex.lock()")
    );
    assert_eq!(
        sites.last().map(|site| usize::from(site.range.start())),
        source.find("let _ = mutex;")
    );
    assert!(sites.last().is_some_and(|site| {
        let facts = [Fact {
            ask: site.question(),
            answer: Answer::Type(Type::Adt {
                origin: Origin::Dependency,
                path: "lock_api::mutex::Mutex".into(),
                arguments: vec![Type::Other],
            }),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        site.check(&facts).is_none()
    }));
    let site = sites.first();
    assert!(site.is_some_and(|site| {
        let facts: Facts = [Fact {
            ask: site.question(),
            answer: Answer::Type(Type::Adt {
                origin: Origin::Dependency,
                path: "lock_api::mutex::MutexGuard".into(),
                arguments: vec![Type::Other],
            }),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        super::Site::check(site, &facts).is_some()
            && super::Site::check(site, &Facts::default()).is_none()
    }));
}
