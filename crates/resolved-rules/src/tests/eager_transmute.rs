use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_semantic_evidence_at_the_written_site() -> Result<(), &'static str> {
    let text = "fn f() { let _ = std::mem::transmute(x); }";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node))
        .ok_or("expected transmute site")?;
    assert_eq!(
        tree.syntax().text().slice(site.range).to_string(),
        "std::mem::transmute(x)"
    );
    assert!(site.finding(&Facts::default()).is_none());
    let facts = [Fact {
        ask: site.question(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    assert_eq!(
        site.finding(&facts).map(|candidate| candidate.lint.name),
        Some(super::LINT.name)
    );
    Ok(())
}

#[test]
fn lazy_edits_wrap_the_whole_argument() -> Result<(), &'static str> {
    let text = "fn f() {
        good.then_some(unsafe { transmute(x) });
        good.then_some((transmute(x)));
        good.then_some(wrap(transmute(x)));
        good.then_some(unsafe { transmute(x); 1 });
        good.then(|| unsafe { transmute(x) });
    }";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let edits: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|n| super::lazy_edit(&n))
        .collect();
    assert_eq!(edits.len(), 2);
    for (edit, start) in edits
        .iter()
        .zip(["unsafe { transmute(x) }", "(transmute(x))"])
    {
        assert_eq!(
            tree.syntax().text().slice(edit.method).to_string(),
            "then_some"
        );
        assert_eq!(
            tree.syntax().text().slice(edit.call).to_string(),
            "transmute(x)"
        );
        assert!(edit.insertion.is_empty());
        let suffix = text
            .get(usize::from(edit.insertion.start())..)
            .ok_or("invalid insertion")?;
        assert!(suffix.starts_with(start));
    }
    Ok(())
}
