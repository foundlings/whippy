use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn reports_only_a_typed_standard_guard_with_a_later_visible_await() {
    let parsed = SourceFile::parse(
        "async fn f(m: &std::sync::Mutex<u8>) { let guard = m.lock().unwrap(); wait().await; drop(guard); } async fn g(m: &std::sync::Mutex<u8>) { { let guard = m.lock().unwrap(); } wait().await; } async fn h(m: &std::sync::Mutex<u8>) { let guard = m.lock().unwrap(); let pending = async { wait().await; }; drop(guard); }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    let facts: Facts = sites
        .iter()
        .map(|site| Fact {
            ask: site.question(),
            answer: Answer::Type(Type::Adt {
                origin: Origin::Builtin,
                path: "sync::MutexGuard".into(),
                arguments: vec![Type::Integer("u8".into())],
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
}
