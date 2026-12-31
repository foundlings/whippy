use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, TextRange};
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
fn emits_each_worker_verified_mutable_call_and_preserves_unknowns()
-> Result<(), Box<dyn std::error::Error>> {
    // Macro arguments are token trees. Model the worker's mapped source spans.
    let text = "fn f() { debug_assert_eq!(mutate(&mut value), missing()); }";
    let Some(site) = site(text) else {
        return Err("missing debug_assert_eq site".into());
    };
    let span = |needle: &str| -> Result<Span, Box<dyn std::error::Error>> {
        let start = text.find(needle).ok_or("missing operand")?;
        Ok(Span {
            start: start.try_into()?,
            end: (start + needle.len()).try_into()?,
        })
    };
    let call = span("mutate(&mut value)")?;
    let unknown = span("missing()")?;
    let range = TextRange::new(call.start.into(), call.end.into());
    let facts = [Fact {
        ask: site.question(),
        provenance: Provenance::Source,
        answer: Answer::DebugAssertionMutations(DebugAssertionMutations {
            calls: vec![call],
            unresolved: vec![unknown],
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
    assert_eq!(site.unresolved(&facts), &[unknown]);
    assert!(site.check(&Facts::default()).is_empty());
    Ok(())
}
