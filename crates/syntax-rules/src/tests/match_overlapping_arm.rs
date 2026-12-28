use super::Intervals;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Constant, Fact, Facts, Provenance};

fn parse(source: &str) -> Option<Intervals> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Intervals::lower(&node))
}

#[test]
fn direct_overlap_needs_no_worker_and_respects_end_order() {
    for (patterns, location) in [
        ("2..=5 => 0, -2..=3 => 1", Some("-2..=3")),
        ("0..4 => 0, 4..8 => 1", None),
        ("0..=4 => 0, 4..8 => 1", Some("0..=4")),
        ("0..=8 => 0, 4..8 => 1", None),
        ("1..=5 if pass => 0, 4..8 => 1", None),
        ("'a'..='f' => 1, 'c'..='z' => 2", None),
        ("..=1 => 0, ..4 => 1", Some("..=1")),
        (
            "0..=0xfffffffffffffffffffffffffffffffe => 0, 2.. => 1",
            Some("0..=0xfffffffffffffffffffffffffffffffe"),
        ),
    ] {
        let source = format!("fn f() {{ match x {{ {patterns}, _ => 2 }} }}");
        let observed = parse(&source).and_then(|query| {
            assert_eq!(query.asks().count(), 0);
            query.check(&Facts::default())
        });
        let text = observed.and_then(|candidate| {
            source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
        });
        assert_eq!(text, location, "{patterns}");
    }
}

#[test]
fn a_named_bound_requires_explicit_evidence() -> Result<(), Box<dyn std::error::Error>> {
    let source = "fn f() { match x { 0..=4 => (), N..=8 => (), _ => () } }";
    let intervals = parse(source).ok_or("missing range")?;
    assert!(intervals.check(&Facts::default()).is_none());
    let asks = intervals.asks().collect::<Vec<_>>();
    let [ask] = asks.as_slice() else {
        return Err("expected one numeric question".into());
    };
    for (value, expected) in [(4, true), (5, false)] {
        let facts = [Fact {
            ask: *ask,
            answer: Answer::Constant(Constant::Integer(value)),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert_eq!(intervals.check(&facts).is_some(), expected);
    }
    Ok(())
}
