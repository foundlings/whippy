use super::check;
use crate::{Kind, Reference, written_msrv::Msrv};
use ra_ap_syntax::{TextRange, TextSize};
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Owner, Provenance};

fn make_reference(name: &str, local_msrv: Option<Msrv>) -> Reference {
    Reference {
        kind: Kind::Method,
        name: name.to_owned(),
        qualifier: None,
        import_as: None,
        asked: TextRange::new(0.into(), 20.into()),
        range: TextRange::new(5.into(), 20.into()),
        local_msrv,
    }
}

fn make_facts(owner: Owner, name: &str) -> Facts {
    [Fact {
        ask: make_reference(name, Some(Msrv::Unspecified)).definition_ask(),
        provenance: Provenance::Source,
        answer: Answer::Definition(Definition::Method {
            owner,
            name: name.to_owned(),
        }),
    }]
    .into_iter()
    .collect()
}

#[test]
fn compares_resolved_option_items_with_local_and_configured_versions() {
    let reference = make_reference("is_none_or", Some(Msrv::Unspecified));
    let facts = make_facts(
        Owner::Inherent {
            origin: Origin::Builtin,
            path: "option::Option".into(),
        },
        "is_none_or",
    );
    assert!(check(&reference, &facts, Some("1.81")).is_some());
    assert!(check(&reference, &facts, Some("1.82")).is_none());
    assert!(check(&reference, &facts, None).is_none());
    let local = make_reference("is_none_or", Some(Msrv::Explicit(1, 83)));
    assert!(check(&local, &facts, Some("1.70")).is_none());
    let end = TextSize::from(15);
    assert_eq!(reference.range.start() + TextSize::of("is_none_or"), end);
}

#[test]
fn requires_a_builtin_option_definition_and_exact_name() {
    let local = make_reference("is_none_or", Some(Msrv::Explicit(1, 70)));
    let custom = make_facts(
        Owner::Inherent {
            origin: Origin::Local,
            path: "Option".into(),
        },
        "is_none_or",
    );
    assert!(check(&local, &custom, Some("1.70")).is_none());
    let other = make_facts(
        Owner::Inherent {
            origin: Origin::Builtin,
            path: "option::Option".into(),
        },
        "map",
    );
    assert!(check(&local, &other, Some("1.70")).is_none());
}

#[test]
fn compares_patch_boundaries_without_accepting_malformed_versions() {
    use ra_ap_syntax::{AstNode, Edition, SourceFile};
    for (version, expected) in [
        ("1.80.1", true),
        ("1.80.2", false),
        ("1.80.3", false),
        ("1.80", true),
        ("1.80.x", false),
        ("1.80.02", false),
    ] {
        let text = format!("#[clippy::msrv = \"{version}\"] fn f() {{ std::thread::sleep(); }}");
        let parsed = SourceFile::parse(&text, Edition::Edition2024);
        let sites: Vec<_> = parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::Site::lower(&node))
            .collect();
        let facts = sites
            .iter()
            .map(|site| Fact {
                ask: site.ask(),
                provenance: Provenance::Source,
                answer: Answer::StableSince(Some(whippy_evidence::StableSince {
                    major: 1,
                    minor: 80,
                    patch: 2,
                    const_call: false,
                })),
            })
            .collect::<Facts>();
        assert_eq!(
            sites.iter().filter_map(|site| site.check(&facts)).count(),
            usize::from(expected),
            "{version}"
        );
    }
}
