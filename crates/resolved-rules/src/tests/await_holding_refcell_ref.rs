use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn distinguishes_refcell_refs_and_requires_an_await_in_their_scope() {
    let parsed = SourceFile::parse(
        "async fn f(c: &std::cell::RefCell<u8>) { let guard = c.borrow_mut(); wait().await; drop(guard); } async fn g(c: &std::cell::RefCell<u8>) { { let guard = c.borrow(); } wait().await; } async fn h(c: &std::cell::RefCell<u8>) { let guard = c.borrow(); let pending = async { wait().await; }; drop(guard); }",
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
                path: "cell::RefMut".into(),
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
