use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Reason};

#[test]
fn requires_standard_result_and_measured_error_layout() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn bad() -> Result<(), [u8; 256]> { Ok(()) }",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    let answers = [
        Answer::Listed(Some("result::Result".into())),
        Answer::Holds(false),
        Answer::Holds(true),
        Answer::Holds(false),
    ];
    let facts = site
        .questions()
        .zip(answers)
        .map(|(ask, answer)| Fact {
            ask,
            answer,
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    let small = site
        .questions()
        .map(|ask| Fact {
            ask,
            answer: if matches!(
                ask.want,
                whippy_evidence::Want::WrittenTypeSmallerThan(128 | u64::MAX)
            ) {
                Answer::Holds(true)
            } else if ask.want == whippy_evidence::Want::GenericErrorLarge {
                Answer::Holds(false)
            } else {
                Answer::Listed(Some("result::Result".into()))
            },
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&small).is_none());
    let unknown = site
        .questions()
        .map(|ask| Fact {
            ask,
            answer: if ask.want == whippy_evidence::Want::WrittenTypeSmallerThan(128) {
                Answer::Holds(false)
            } else if ask.want == whippy_evidence::Want::WrittenTypeSmallerThan(u64::MAX) {
                Answer::Unavailable(Reason::UnknownLayout)
            } else if ask.want == whippy_evidence::Want::GenericErrorLarge {
                Answer::Holds(false)
            } else {
                Answer::Listed(Some("result::Result".into()))
            },
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&unknown).is_none());
    Ok(())
}

#[test]
fn checks_explicit_closure_result_return_types() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f() { let closure = || -> Result<(), [u8; 256]> { Ok(()) }; let _ = closure; }",
        Edition::CURRENT,
    );
    let mut sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node));
    let site = sites.next().ok_or("missing closure site")?;
    assert!(sites.next().is_none());
    let answers = [
        Answer::Listed(Some("result::Result".into())),
        Answer::Holds(false),
        Answer::Holds(true),
        Answer::Holds(false),
    ];
    let facts = site
        .questions()
        .zip(answers)
        .map(|(ask, answer)| Fact {
            ask,
            answer,
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn requires_semantic_proof_for_explicit_ok_closures() {
    let parsed = SourceFile::parse(
        "fn f() { let closure = || Ok::<(), [u8; 256]>(()); let _ = closure; }",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node));
    assert!(site.is_some_and(|site| site.check(&Facts::default()).is_none()));
    let inferred = SourceFile::parse("fn f() { let c = || Ok(()); }", Edition::CURRENT);
    assert!(
        inferred
            .tree()
            .syntax()
            .descendants()
            .all(|node| Site::lower(&node).is_none())
    );
}

#[test]
fn lowers_local_result_alias_returns() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "type Large = [u8; 256]; type Fallible<T> = Result<T, Large>; fn f() -> Fallible<()> { Ok(()) }",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing aliased result site")?;
    let facts = site
        .questions()
        .map(|ask| Fact {
            ask,
            answer: match ask.want {
                whippy_evidence::Want::LargeResultAlias(128) => Answer::Holds(true),
                whippy_evidence::Want::BuiltinTypePath => {
                    Answer::Listed(Some("result::Result".into()))
                },
                whippy_evidence::Want::WrittenTypeSmallerThan(128) => Answer::Holds(false),
                whippy_evidence::Want::WrittenTypeSmallerThan(u64::MAX) => Answer::Holds(true),
                whippy_evidence::Want::GenericErrorLarge => Answer::Holds(false),
                _ => Answer::Unavailable(Reason::Unresolved),
            },
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn lowers_explicit_ok_closure_result_arguments() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "type Large = [u8; 256]; fn f() { let closure = || Ok::<(), Large>(()); let _ = closure; }",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing explicit Ok result site")?;
    let facts = site
        .questions()
        .map(|ask| Fact {
            ask,
            answer: match ask.want {
                whippy_evidence::Want::BuiltinTypePath => {
                    Answer::Listed(Some("result::Result".into()))
                },
                whippy_evidence::Want::WrittenTypeSmallerThan(128) => Answer::Holds(false),
                whippy_evidence::Want::WrittenTypeSmallerThan(u64::MAX) => Answer::Holds(true),
                whippy_evidence::Want::GenericErrorLarge => Answer::Holds(false),
                whippy_evidence::Want::StandardItem(whippy_evidence::StandardItem::ResultOk) => {
                    Answer::Holds(true)
                },
                _ => Answer::Unavailable(Reason::Unresolved),
            },
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
