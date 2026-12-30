use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn reports_a_direct_local_supertrait_bound() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "trait Parent {} trait Child: Parent {} fn f() -> impl Child + Parent { todo!() }",
        Edition::CURRENT,
    );
    let root = parsed.tree().syntax().clone();
    let site = root
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing site")?;
    use whippy_evidence::{Answer, Fact, Facts, Provenance};
    let mut asks = site.questions();
    let child = asks.next().ok_or("missing child")?;
    let parent = asks.next().ok_or("missing parent")?;
    assert!(asks.next().is_none());
    assert_eq!(site.check(&Facts::default()).count(), 0);
    let facts = [Fact {
        ask: parent,
        provenance: Provenance::Source,
        answer: Answer::Spans(vec![child.span]),
    }]
    .into_iter()
    .collect::<Facts>();
    let mut diagnostics = site.check(&facts);
    let (candidate, message) = diagnostics.next().ok_or("missing diagnostic")?;
    assert_eq!(candidate.lint.name, "clippy::implied_bounds_in_impls");
    assert_eq!(crate::span(candidate.range), parent.span);
    assert_eq!(
        message,
        "this bound is already specified as the supertrait of `Child`"
    );
    assert!(diagnostics.next().is_none());
    assert_eq!(
        root.descendants()
            .filter_map(ast::ImplTraitType::cast)
            .count(),
        1
    );
    Ok(())
}
