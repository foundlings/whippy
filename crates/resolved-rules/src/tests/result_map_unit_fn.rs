use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Origin, Provenance, Type};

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
