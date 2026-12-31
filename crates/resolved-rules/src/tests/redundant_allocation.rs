use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn reports_only_resolved_same_pointer_wrappers() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn nested(_: Box<Box<u8>>) {} fn plain(_: Box<u8>) {}",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .find_map(|ty| Site::lower(&ty))
        .ok_or("missing nested pointer")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = site
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: if ask.want == whippy_evidence::Want::WrittenTypeSized {
                Answer::Holds(true)
            } else {
                Answer::Listed(Some("boxed::Box".into()))
            },
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn lowers_direct_reference_payloads_in_signatures_and_fields() {
    let parsed = SourceFile::parse(
        r#"
        struct Record<'a> { boxed: Box<&'a u8>, shared: std::rc::Rc<&'a mut u8> }
        enum Choice<'a> { Boxed(Box<&'a u8>), Shared(std::sync::Arc<&'a u8>) }
        fn direct<'a>(_: Box<&'a u8>, _: std::rc::Rc<&'a mut u8>, _: std::sync::Arc<&'a u8>) {
            let _: Box<&'a u8>;
        }
        struct Referent<'a>(&'a u8);
        fn wrapped(_: Box<Referent<'_>>) {}
        "#,
        Edition::CURRENT,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .filter_map(Site::lower)
        .collect();
    assert_eq!(sites.len(), 7);
    let paths = [
        "alloc::boxed::Box",
        "alloc::rc::Rc",
        "alloc::boxed::Box",
        "alloc::sync::Arc",
        "alloc::boxed::Box",
        "alloc::rc::Rc",
        "alloc::sync::Arc",
    ];
    for (site, path) in sites.iter().zip(paths) {
        let facts = site
            .questions()
            .map(|ask| Fact {
                ask,
                provenance: Provenance::Source,
                answer: Answer::Listed(Some(path.into())),
            })
            .collect();
        assert!(site.check(&facts).is_some());
    }
}
