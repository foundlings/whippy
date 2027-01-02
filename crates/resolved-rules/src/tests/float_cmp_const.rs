use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Fact, Provenance};

#[test]
fn array_diagnostics_require_matching_width_and_length() {
    use FloatConstValue::{NonzeroF32Array, NonzeroF64Array, Other};
    let parsed = SourceFile::parse("fn f() { A != B; }", Edition::Edition2024);
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Comparison::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        for (right, report) in [
            (NonzeroF32Array(2), true),
            (NonzeroF32Array(3), false),
            (NonzeroF64Array(2), false),
            (Other, false),
        ] {
            let facts = Facts::from_iter(
                site.asks()
                    .filter(|ask| ask.want == Want::FloatConstValue)
                    .zip([NonzeroF32Array(2), right])
                    .map(|(ask, value)| Fact {
                        ask,
                        answer: Answer::FloatConstValue(value),
                        provenance: Provenance::Source,
                    }),
            );
            assert_eq!(
                site.check(&facts).map(|(_, edit)| edit),
                report.then_some(None)
            );
        }
    }
}

#[test]
fn only_equality_assertions_ask_for_expanded_operands() {
    let parsed = SourceFile::parse(
        "fn f() { assert_eq!(A, x); core::assert_ne!(y, B); assert!(x); debug_assert_eq!(x, B); }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Comparison::lower(&node))
        .collect();
    assert_eq!(sites.len(), 2);
    for site in sites {
        assert!(site.check(&Facts::default()).is_none());
        assert_eq!(
            site.asks().map(|ask| ask.want).collect::<Vec<_>>(),
            [Want::FloatComparison]
        );
    }
}
