use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn a_binding_needs_unit_evidence() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { let x = call(); let _: () = call(); }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    let [site] = sites.as_slice() else {
        return Err("expected only unannotated binding");
    };
    let ask = site.ask();
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn underscore_assignment_accepts_supported_rhs_and_edits_prefix() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f(x: bool) { _ = call(); _ = if x { call() } else { call() }; _ = { call(); }; let y = call(); }",
        Edition::Edition2024,
    ).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    let [call, conditional, block, binding] = sites.as_slice() else {
        return Err("expected three assignments and one binding");
    };
    for site in [call, conditional, block, binding] {
        let ask = site.ask();
        let facts = [Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert!(site.check(&facts).is_some());
    }
    assert!(call.edit().is_some());
    assert!(binding.edit().is_none());
    Ok(())
}

#[test]
fn assignment_edit_does_not_remove_comments() -> Result<(), &'static str> {
    let tree = SourceFile::parse("fn f() { _ /* keep */ = call(); }", Edition::Edition2024).tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    let [site] = sites.as_slice() else {
        return Err("expected one assignment");
    };
    assert!(site.edit().is_none());
    Ok(())
}
