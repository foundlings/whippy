use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_resolved_evidence() -> Result<(), &'static str> {
    let parsed = SourceFile::parse("fn f(_: Vec<Box<u8>>) {}", Edition::CURRENT);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .find_map(|ty| Site::lower(&ty))
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = site
        .questions(&[])
        .zip([
            Answer::Listed(Some("vec::Vec".into())),
            Answer::Listed(Some("boxed::Box".into())),
            Answer::Holds(true),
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
fn explicit_allocators_require_positive_evidence() -> Result<(), &'static str> {
    for (ty, positive, negative) in [
        (
            "Vec<Box<u8>, Global>",
            Answer::Listed(Some("alloc::Global".into())),
            Answer::Listed(Some("alloc::System".into())),
        ),
        (
            "Vec<Box<u8, A>, B>",
            Answer::Holds(true),
            Answer::Holds(false),
        ),
    ] {
        let parsed = SourceFile::parse(&format!("struct Data({ty});"), Edition::CURRENT);
        let site = parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(ast::Type::cast)
            .find_map(|ty| Site::lower(&ty))
            .ok_or("missing explicit allocator site")?;
        assert_eq!(site.replacement, "Vec<u8>");
        for (proof, expected) in [
            (None, false),
            (Some(negative), false),
            (Some(positive), true),
        ] {
            let answers = [
                Answer::Listed(Some("vec::Vec".into())),
                Answer::Listed(Some("boxed::Box".into())),
                Answer::Holds(true),
            ];
            let facts = site
                .questions(&[])
                .zip(answers.into_iter().chain(proof))
                .map(|(ask, answer)| Fact {
                    ask,
                    provenance: Provenance::Source,
                    answer,
                })
                .collect();
            assert_eq!(site.check(&facts).is_some(), expected);
        }
    }
    Ok(())
}
