use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn standard_result_and_unit_or_never_callback_are_required() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { value.map(|_| side_effect()); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("map missing")?;
    let [receiver, callback] = site.asks();
    let facts = |answer| {
        [
            Fact {
                ask: receiver,
                answer: Answer::Type(Type::Adt {
                    origin: Origin::Builtin,
                    path: "core::result::Result".to_owned(),
                    arguments: Vec::new(),
                }),
                provenance: Provenance::Source,
            },
            Fact {
                ask: callback,
                answer,
                provenance: Provenance::Source,
            },
        ]
        .into_iter()
        .collect::<Facts>()
    };
    assert!(site.check(&facts(Answer::Holds(true))).is_some());
    assert!(site.check(&facts(Answer::Type(Type::Never))).is_some());
    assert!(site.check(&facts(Answer::Holds(false))).is_none());
    let option: Facts = [
        Fact {
            ask: receiver,
            answer: Answer::Type(Type::Adt {
                origin: Origin::Builtin,
                path: "core::option::Option".to_owned(),
                arguments: Vec::new(),
            }),
            provenance: Provenance::Source,
        },
        Fact {
            ask: callback,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    assert!(site.check(&option).is_none());
    Ok(())
}

#[test]
fn standard_result_and_unit_callback_are_both_required() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { value.map(|_| side_effect()); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("map missing")?;
    let [receiver, output] = site.asks();
    let unit = Fact {
        ask: output,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    };
    assert!(
        site.check(
            &[
                Fact {
                    ask: receiver,
                    answer: Answer::Type(Type::Adt {
                        origin: Origin::Builtin,
                        path: "core::result::Result".to_owned(),
                        arguments: Vec::new(),
                    }),
                    provenance: Provenance::Source,
                },
                unit,
            ]
            .into_iter()
            .collect()
        )
        .is_some()
    );
    assert!(
        site.check(
            &[
                Fact {
                    ask: output,
                    answer: Answer::Holds(false),
                    provenance: Provenance::Source,
                },
                Fact {
                    ask: receiver,
                    answer: Answer::Type(Type::Adt {
                        origin: Origin::Local,
                        path: "app::Result".to_owned(),
                        arguments: Vec::new(),
                    }),
                    provenance: Provenance::Source,
                },
            ]
            .into_iter()
            .collect()
        )
        .is_none()
    );
    Ok(())
}
