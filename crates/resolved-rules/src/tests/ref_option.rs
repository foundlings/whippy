use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

fn site(source: &str) -> Option<Site> {
    let parsed = SourceFile::parse(source, Edition::CURRENT);
    parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

fn resolved(site: &Site) -> Facts {
    site.questions()
        .into_iter()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Listed(Some("option::Option".into())),
        })
        .collect()
}

#[test]
fn suggests_parameter_and_return_type_edits() -> Result<(), &'static str> {
    for (source, expected) in [
        ("fn inspect(value: &Option<u8>) {}", "Option<&u8>"),
        (
            "fn borrow<'a>(value: &'a std::option::Option<String>) {}",
            "std::option::Option<&'a String>",
        ),
        (
            "fn output() -> &'static Option<u32> { todo!() }",
            "Option<&'static u32>",
        ),
    ] {
        let site = site(source).ok_or("missing site")?;
        assert!(site.check(&Facts::default()).is_none());
        let (_, edit) = site.check(&resolved(&site)).ok_or("missing edit")?;
        assert_eq!(edit.replacement, expected);
    }
    Ok(())
}

#[test]
fn rejects_unsupported_shapes_and_missing_evidence() {
    for source in [
        "fn mutable(value: &mut Option<u8>) {}",
        "fn nested_mut(value: &Option<&mut u8>) {}",
        "fn local() { let _: &Option<u8> = &None; }",
        "impl Foo { fn f(value: &Option<u8>) {} }",
        "fn nested(value: &Option<&u8>) {}",
        "pub fn exported(value: &Option<u8>) {}",
        "fn multiple(value: &Option<u8>) -> &Option<u16> { todo!() }",
    ] {
        assert!(site(source).is_none(), "unexpected site for {source}");
    }
}

#[test]
fn rejects_custom_option_evidence() -> Result<(), &'static str> {
    let site = site("mod custom { struct Option<T>(T); fn inspect(value: &Option<u8>) {} }")
        .ok_or("missing site")?;
    let facts = site
        .questions()
        .into_iter()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Listed(Some("custom::Option".into())),
        })
        .collect();
    assert!(site.check(&facts).is_none());
    Ok(())
}
