use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn only_multiline_unterminated_tails_need_unit_evidence() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f() { call() } fn g() {\ncall();\n} fn h() {\ncall()\n}",
        Edition::Edition2024,
    );
    let tails: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Tail::lower(&node))
        .collect();
    let [tail] = tails.as_slice() else {
        return Err("expected one tail");
    };
    assert!(tail.check(&Facts::default()).is_none());
    assert_eq!(tail.question().want, Want::Unit);
    let facts = [Fact {
        ask: tail.question(),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(tail.check(&facts).is_some());
    Ok(())
}
