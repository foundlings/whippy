use ra_ap_syntax::{AstNode, Edition, SourceFile, ast::MethodCallExpr};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn site(body: &str) -> Option<crate::extraction::Site> {
    let source = format!("fn check() {{ {body} }}");
    SourceFile::parse(&source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .filter_map(MethodCallExpr::cast)
        .find_map(|call| super::lower(&call))
}

#[test]
fn checks_a_direct_drain_statement_and_asks_semantics() -> Result<(), &'static str> {
    let source = "fn check() { values.drain(0..values.len()); }";
    let file = SourceFile::parse(source, Edition::CURRENT).tree();
    let candidate = file
        .syntax()
        .descendants()
        .filter_map(MethodCallExpr::cast)
        .find_map(|call| super::lower(&call))
        .ok_or("missing direct drain statement")?;
    let question = candidate.question();
    assert_eq!(question.want, Want::ClearWithDrain);
    assert_eq!(
        usize::from(candidate.range.start()),
        source.find("drain").ok_or("missing method name")?
    );
    assert!(candidate.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask: question,
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    assert!(candidate.check(&facts).is_some());
    Ok(())
}

#[test]
fn leaves_range_and_resolution_checks_to_the_worker() {
    assert!(site("let iter = values.drain(..);").is_none());
    assert!(site("values.drain(1..);").is_some());
    assert!(site("values.drain(..).count();").is_none());
    assert!(site("drop(values.drain(..));").is_none());
}
