use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn lowers_written_nan_comparison_operators_and_orders() {
    let source = SourceFile::parse(
        "fn f(a: f32, b: f32, c: f64, d: f64) { a == f32::NAN; f64::NAN != d; a < f32::NAN; f32::NAN <= b; c > f64::NAN; f64::NAN >= d; f32::NAN == a; b != f32::NAN; f64::NAN < d; a <= f64::NAN; f64::NAN > c; b >= f32::NAN; &(a) == &(f32::NAN); (&f64::NAN) != (&d); }",
        Edition::Edition2024,
    );
    assert!(source.errors().is_empty());
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Comparison::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 14);
}

#[test]
fn requires_typed_primitive_constant_evidence() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "fn f(value: f32) { value == f32::NAN; }",
        Edition::Edition2024,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::Comparison::lower(&node))
        .ok_or("missing direct NaN comparison")?;
    let quiet = site
        .asks()
        .into_iter()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(false),
            provenance: Provenance::Source,
        })
        .collect::<Facts>();
    assert!(site.check(&quiet).is_none());

    let question = site
        .asks()
        .into_iter()
        .last()
        .ok_or("missing primitive NaN question")?;
    let positive = Facts::from_iter([Fact {
        ask: question,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]);
    assert!(site.check(&positive).is_some());
    Ok(())
}

#[test]
fn ordinary_comparisons_need_no_nan_queries() {
    let source = SourceFile::parse(
        "fn compare(a: f64, b: f64) { let _ = a < b; let _ = a != f64::INFINITY; let _ = f64::NAN >= b; }",
        Edition::Edition2024,
    );
    let queries = source.tree().syntax().descendants()
        .filter_map(|node| super::Comparison::lower(&node))
        .flat_map(super::Comparison::asks)
        .count();
    assert_eq!(queries, 1);
}
