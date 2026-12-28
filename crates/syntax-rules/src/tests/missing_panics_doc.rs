use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Provenance, Type};

#[test]
fn written_panic_shapes_require_builtin_identity() {
    let tree = SourceFile::parse(
        "fn f() { panic!(); debug_assert!(false); value.expect(\"missing\"); }",
        Edition::CURRENT,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Trigger::lower(&node))
        .collect();
    assert_eq!(sites.len(), 2);
    for site in sites {
        assert!(!site.proved(&Facts::default()));
        let answer = match site {
            super::Trigger::Macro(_) => Answer::Definition(Definition::Macro {
                origin: Origin::Builtin,
                path: "std::panic".to_owned(),
                listed: None,
            }),
            super::Trigger::Method { .. } => Answer::Type(Type::Reference(Box::new(Type::Adt {
                origin: Origin::Builtin,
                path: "result::Result".to_owned(),
                arguments: Vec::new(),
            }))),
        };
        let facts = [Fact {
            ask: site.question(),
            answer,
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert!(site.proved(&facts));
    }
}

#[test]
fn does_not_follow_overloaded_dereferences_to_find_a_panic() {
    let source = "fn f() { boxed.unwrap(); }";
    let tree = SourceFile::parse(source, Edition::CURRENT).tree();
    let trigger = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Trigger::lower(&node));
    assert!(trigger.is_some());
    if let Some(trigger) = trigger {
        let facts = [Fact {
            ask: trigger.question(),
            answer: Answer::Type(Type::Adt {
                origin: Origin::Builtin,
                path: "boxed::Box".to_owned(),
                arguments: vec![Type::Adt {
                    origin: Origin::Builtin,
                    path: "option::Option".to_owned(),
                    arguments: Vec::new(),
                }],
            }),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert!(!trigger.proved(&facts));
    }
}
