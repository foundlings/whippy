use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Owner, PointerCheck, Provenance, Type, Want};

#[test]
fn requires_standard_arc_identity_and_a_concrete_known_non_send_type() {
    let parsed = SourceFile::parse(
        "use std::sync::Arc; use std::cell::RefCell; fn f() { let _ = Arc::new(RefCell::new(1)); let _ = Arc::new(1_u8); } mod custom { pub struct Arc; impl Arc { pub fn new<T>(value: T) -> T { value } } } fn g() { let _ = custom::Arc::new(RefCell::new(1)); }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    let mut facts = Vec::new();
    for site in &sites {
        let asks = site.asks();
        let mut asks = asks.into_iter();
        let (Some(definition_ask), Some(type_ask)) = (asks.next(), asks.next()) else {
            continue;
        };
        let call_text = parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(ast::CallExpr::cast)
            .find(|call| call.syntax().text_range() == site.range)
            .map(|call| call.syntax().text().to_string());
        let custom = call_text
            .as_deref()
            .is_some_and(|text| text.contains("custom::Arc::new"));
        let non_send = call_text
            .as_deref()
            .is_some_and(|text| text.contains("Arc::new(RefCell"));
        facts.push(Fact {
            ask: definition_ask,
            answer: Answer::Definition(Definition::Method {
                owner: Owner::Inherent {
                    origin: if custom {
                        Origin::Local
                    } else {
                        Origin::Builtin
                    },
                    path: if custom { "custom::Arc" } else { "sync::Arc" }.into(),
                },
                name: "new".into(),
            }),
            provenance: Provenance::Source,
        });
        facts.push(Fact {
            ask: type_ask,
            answer: Answer::Type(if non_send {
                Type::Adt {
                    origin: Origin::Builtin,
                    path: "cell::RefCell".into(),
                    arguments: vec![Type::Integer("i32".into())],
                }
            } else {
                Type::Integer("i32".into())
            }),
            provenance: Provenance::Source,
        });
    }
    let facts: Facts = facts.into_iter().collect();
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


#[test]
fn asks_for_raw_pointer_evidence_only_for_explicit_pointer_cast_arguments() {
    let parsed = SourceFile::parse(
        "use std::sync::Arc; fn f() { let _ = Arc::new(&7 as *const i32); let _ = Arc::new(&mut 8 as *mut i32); let _ = Arc::new(&9); }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    let wants = sites
        .iter()
        .map(|site| site.asks().into_iter().map(|ask| ask.want).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let pointer_wants = vec![
        Want::Definition,
        Want::PointerCheck(PointerCheck::RawPointerOperand),
    ];
    assert_eq!(
        wants,
        [
            pointer_wants.clone(),
            pointer_wants,
            vec![Want::Definition, Want::Type],
        ]
    );
    for site in sites.iter().take(2) {
        let asks = site.asks();
        let mut facts = Vec::new();
        for ask in asks {
            facts.push(Fact {
                ask,
                answer: if ask.want == Want::Definition {
                    Answer::Definition(Definition::Method {
                        owner: Owner::Inherent {
                            origin: Origin::Builtin,
                            path: "sync::Arc".into(),
                        },
                        name: "new".into(),
                    })
                } else {
                    Answer::Holds(true)
                },
                provenance: Provenance::Source,
            });
        }
        let facts: Facts = facts.into_iter().collect();
        let candidate = super::Site::check(site, &facts);
        assert!(candidate.is_some());
        assert!(candidate.is_some_and(|candidate| {
            candidate.message == "usage of an `Arc` that is not `Send` and `Sync`"
        }));
    }
}
