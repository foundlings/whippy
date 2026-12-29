use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn requires_mutable_receiver_provenance_and_standard_mutex_type() {
    let parsed = SourceFile::parse(
        "use std::sync::Mutex; fn f(mutex: &mut Mutex<u8>) { mutex.lock(); } struct Custom; impl Custom { fn lock(&mut self) {} } fn g() { let mut value = Custom; value.lock(); } fn h() { let mutex = Mutex::new(1_u8); let mixed = &mut &mutex; mixed.lock(); } fn i() { let mut mutex = Mutex::new(1_u8); mutex.lock(); }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
    let facts: Facts = sites
        .iter()
        .enumerate()
        .map(|(index, site)| Fact {
            ask: site.question(),
            answer: Answer::Type(if index != 1 {
                Type::Adt {
                    origin: Origin::Builtin,
                    path: "sync::Mutex".into(),
                    arguments: vec![Type::Integer("u8".into())],
                }
            } else {
                Type::Adt {
                    origin: Origin::Local,
                    path: "Custom".into(),
                    arguments: Vec::new(),
                }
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
