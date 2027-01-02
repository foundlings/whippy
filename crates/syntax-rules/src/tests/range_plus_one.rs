use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

#[test]
fn recognizes_only_used_exclusive_ranges_and_both_operand_orders() {
    let source = SourceFile::parse(
        "fn f() { for _ in 0..(9 + 1) {} for _ in 0..1 + 9 {}
         for _ in 0..=9 + 1 {} for _ in 0..9 + 2 {} let _ = 0..9 + 1; }",
        Edition::Edition2024,
    );
    let file = source.tree();
    let spans: Vec<_> = file
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .filter_map(|site| site.check(&Facts::default()))
        .map(|site| file.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(spans, ["0..(9 + 1)", "0..1 + 9"]);
}

#[test]
fn arguments_require_positive_call_evidence() {
    use whippy_evidence::{Answer, Fact, Provenance};
    let source = SourceFile::parse(
        "fn f(flag: bool) {
            take(2..8 + 1);
            take({ 3..9 + 1 });
            v.drain(0..4 + 1);
            take(if flag { 1..2 } else { 1..3 + 1 });
            take(1..=2 - 1);
            let _ = 0..8 + 1;
        }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect();
    assert_eq!(sites.len(), 3);
    for site in sites {
        assert!(site.check(&Facts::default()).is_none());
        for holds in [false, true] {
            let facts = site
                .asks()
                .map(|ask| Fact {
                    ask,
                    answer: Answer::Holds(holds),
                    provenance: Provenance::Source,
                })
                .collect();
            assert_eq!(site.check(&facts).is_some(), holds);
        }
    }
}
