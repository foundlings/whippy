use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn standard_option_and_unit_callback_are_both_required() -> Result<(), &'static str> {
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
    let option = Fact {
        ask: receiver,
        answer: Answer::Type(Type::Adt {
            origin: Origin::Builtin,
            path: "core::option::Option".to_owned(),
            arguments: Vec::new(),
        }),
        provenance: Provenance::Source,
    };
    let unit = Fact {
        ask: output,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    };
    let facts: Facts = [option, unit].into_iter().collect();
    assert!(site.check(&facts).is_some());
    let non_option: Facts = [
        Fact {
            ask: receiver,
            answer: Answer::Type(Type::Adt {
                origin: Origin::Local,
                path: "app::Option".to_owned(),
                arguments: Vec::new(),
            }),
            provenance: Provenance::Source,
        },
        Fact {
            ask: output,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    assert!(site.check(&non_option).is_none());
    Ok(())
}
