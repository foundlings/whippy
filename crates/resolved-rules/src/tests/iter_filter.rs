use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn lowers_option_and_result_predicates_with_reference_patterns() {
    let source = "fn f(a: impl Iterator<Item = Option<u8>>, b: impl Iterator<Item = Result<u8, ()>>) { let _ = a.filter(Option::is_some); let _ = b.filter(|&item| { item.is_ok() }); }";
    let found = sites(source);
    assert_eq!(found.len(), 2);
    let mut found = found.iter();
    let some = found.next();
    let ok = found.next();
    assert!(some.is_some_and(|site| site.lint().name == "clippy::iter_filter_is_some"));
    assert!(ok.is_some_and(|site| site.lint().name == "clippy::iter_filter_is_ok"));
    assert!(some.is_some_and(|site| {
        let question = site.question();
        question.want == Want::IteratorFilterSome
            && question.span.start < site.range.start().into()
            && question.span.end == site.range.end().into()
    }));
    assert!(ok.is_some_and(|site| {
        let question = site.question();
        question.want == Want::IteratorFilterOk
            && question.span.start < site.range.start().into()
            && question.span.end == site.range.end().into()
    }));
}

#[test]
fn rejects_comments_side_effects_and_following_map() {
    let found = sites(
        "fn f(a: impl Iterator<Item = Option<u8>>) { let _ = a.filter(/* keep */ Option::is_some); let _ = a.filter(|item| { inspect(); item.is_some() }); let _ = a.filter(|item| item.is_some()).map(|item| item); }",
    );
    assert!(found.is_empty());
}

#[test]
fn rejects_a_predicate_that_does_not_use_the_parameter() {
    let source = SourceFile::parse(
        "fn f(a: impl Iterator<Item = Option<u8>>) { let other = Some(1); let _ = a.filter(|item| other.is_some()); }",
        Edition::CURRENT,
    );
    let calls = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter(|call| call.name_ref().is_some_and(|name| name.text() == "filter"))
        .collect::<Vec<_>>();
    assert!(
        calls
            .iter()
            .all(|call| Site::lower(call.syntax()).is_none())
    );
}

#[test]
fn emits_only_when_semantic_evidence_holds() -> Result<(), &'static str> {
    let site = sites(
        "fn f(a: impl Iterator<Item = Option<u8>>) { let _ = a.filter(|item| item.is_some()); }",
    )
    .into_iter()
    .next()
    .ok_or("missing filter site")?;
    assert!(site.check(&Facts::default()).is_none());
    let question = site.question();
    let evidence = [Fact {
        ask: question,
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    assert!(site.check(&evidence).is_some());
    Ok(())
}

#[test]
fn replaces_the_filter_suffix_only_in_the_pedantic_group() {
    let source = "fn f() { let _ = it.filter(Option::is_some); }";
    let found = sites(source);
    assert_eq!(found.len(), 1);
    for site in found {
        assert_eq!(
            source.get(std::ops::Range::from(site.range)),
            Some("filter(Option::is_some)")
        );
        assert_eq!(site.lint().groups, &["clippy::pedantic"]);
    }
}

#[test]
fn comments_outside_the_replacement_do_not_hide_filters() {
    assert_eq!(
        sites("fn f() { let _ = foo(/* keep */).filter(Result::is_ok); }").len(),
        1
    );
}
