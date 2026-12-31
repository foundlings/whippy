use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

fn site(source: &str) -> Result<Site, &'static str> {
    let parsed = SourceFile::parse(source, Edition::CURRENT);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .filter_map(|ty| Site::lower(&ty))
        .find(|site| site.questions(&[]).next().is_some())
        .ok_or("missing site")
}

#[test]
fn requires_resolved_wrapper_and_buffer() -> Result<(), &'static str> {
    let site = site("struct Holder { value: Rc<String> }")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = site
        .questions(&[])
        .zip([
            Answer::Listed(Some("rc::Rc".into())),
            Answer::Listed(Some("string::String".into())),
        ])
        .map(|(ask, answer)| Fact {
            ask,
            provenance: Provenance::Source,
            answer,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn rejects_custom_wrapper_and_non_buffer() -> Result<(), &'static str> {
    let custom = site("struct Holder { value: Rc<String> }")?;
    let custom_facts = custom
        .questions(&[])
        .zip([
            Answer::Listed(Some("my_crate::Rc".into())),
            Answer::Listed(Some("string::String".into())),
        ])
        .map(|(ask, answer)| Fact {
            ask,
            provenance: Provenance::Source,
            answer,
        })
        .collect();
    assert!(custom.check(&custom_facts).is_none());

    let non_buffer = site("struct Holder { value: Rc<String> }")?;
    let non_buffer_facts = non_buffer
        .questions(&[])
        .zip([
            Answer::Listed(Some("rc::Rc".into())),
            Answer::Listed(Some("local::String".into())),
        ])
        .map(|(ask, answer)| Fact {
            ask,
            provenance: Provenance::Source,
            answer,
        })
        .collect();
    assert!(non_buffer.check(&non_buffer_facts).is_none());
    Ok(())
}

#[test]
fn follows_restriction_defaults() {
    assert_eq!(super::LINT.default, whippy_levels::Level::Allow);
    assert_eq!(super::LINT.groups, &["clippy::restriction"]);
}

#[test]
fn direct_fields_and_signatures_only() {
    for input in [
        "const ITEM: Rc<String> = make();",
        "static ITEM: Arc<String> = make();",
        "fn nested(_: Option<Rc<String>>) {}",
        "trait Example { fn required(_: Rc<String>); }",
    ] {
        assert!(site(input).is_err(), "{input}");
    }
}
