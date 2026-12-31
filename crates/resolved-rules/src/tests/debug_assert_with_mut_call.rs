use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, DebugAssertionMutations, Fact, Facts, Provenance, Span, Want};

fn site(text: &str) -> Option<Site> {
    let source = SourceFile::parse(text, Edition::Edition2024);
    source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

#[test]
fn requests_only_written_debug_assertion_macros() {
    let direct = site("fn f() { debug_assert!(mutate(&mut value)); }");
    assert!(direct.is_some_and(|site| site.question().want == Want::DebugAssertionMutation));
    assert!(site("fn f() { assert!(mutate(&mut value)); }").is_none());
    assert!(site("fn f() { debug_assertions!(); }").is_none());
}

#[test]
fn emits_each_worker_verified_mutable_call_and_preserves_unknowns() {
    let source = SourceFile::parse(
        "fn f() { debug_assert!(mutate(&mut value)); }",
        Edition::Edition2024,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node));
    assert!(site.is_some());
    let Some(site) = site else {
        return;
    };
    let call = source
        .tree()
        .syntax()
        .descendants()
        .find_map(ast::CallExpr::cast);
    assert!(call.is_some());
    let Some(call) = call else {
        return;
    };
    let range = call.syntax().text_range();
    let ask = site.question();
    let facts = vec![Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::DebugAssertionMutations(DebugAssertionMutations {
            calls: vec![Span {
                start: range.start().into(),
                end: range.end().into(),
            }],
            unresolved: vec![Span {
                start: range.start().into(),
                end: range.end().into(),
            }],
        }),
    }]
    .into_iter()
    .collect::<Facts>();
    let findings = site.check(&facts);
    assert_eq!(findings.len(), 1);
    assert!(
        findings
            .first()
            .is_some_and(|finding| finding.range == range)
    );
    assert_eq!(site.unresolved(&facts).len(), 1);
    assert!(site.check(&Facts::default()).is_empty());
}
