use super::Site;
use ra_ap_syntax::{Edition, SourceFile, TextRange};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(text: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(text, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

fn facts(sites: &[Site], source: &str, positive_patterns: &[&str]) -> Facts {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    sites
        .iter()
        .flat_map(Site::asks)
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(
                ask.want == Want::PatternAdjustment
                    && positive_patterns.iter().any(|pattern| {
                        parsed
                            .tree()
                            .syntax()
                            .text()
                            .slice(TextRange::new(ask.span.start.into(), ask.span.end.into()))
                            .to_string()
                            == *pattern
                    }),
            ),
        })
        .collect::<Facts>()
}

fn findings(sites: &[Site], source: &str, positive_patterns: &[&str]) -> usize {
    let facts = facts(sites, source, positive_patterns);
    sites
        .iter()
        .filter(|site| site.check(&facts).is_some())
        .count()
}

#[test]
fn recovers_written_match_let_and_parameter_controls() {
    let source = "\
        fn parameter((_left, _right): &(i32, i32)) {}\
        fn body(value: &Option<i32>, pair: &(i32, i32)) {\
            match value { Some(_) => (), None => () }\
            if let Some(_) = value {}\
            while let Some(_) = value { break; }\
            let (_left, _right) = pair;\
            let closure = |(_left, _right): &(i32, i32)| ();\
            let _ = closure;\
        }\
    ";
    let sites = sites(source);
    assert_eq!(
        findings(
            &sites,
            source,
            &["(_left, _right)", "Some(_)"],
        ),
        6
    );
}

#[test]
fn emits_once_for_a_match_and_accepts_mutable_adjustments() {
    let source = "fn f(value: &mut Option<i32>) { match value { Some(_) => (), None => () } }";
    let sites = sites(source);
    assert_eq!(findings(&sites, source, &["Some(_)"],), 1);
}

#[test]
fn includes_nested_patterns_and_or_alternatives() {
    let source = "\
        enum Value<'a> { A(&'a Option<i32>), B }\
        struct Record<'a> { nested: &'a Option<i32> }\
        struct Tuple<'a>(&'a Option<i32>);\
        fn f(value: &Value<'_>, record: &Record<'_>, tuple: &Tuple<'_>, pair: &(i32, i32)) {\
            if let Value::A(Some(_)) | Value::B = value {}\
            let Record { nested: Some(_) } = record;\
            let Tuple(Some(_)) = tuple;\
            let (_left, _right) = pair;\
        }\
    ";
    let sites = sites(source);
    assert_eq!(
        findings(
            &sites,
            source,
            &[
                "Value::A(Some(_)) | Value::B",
                "Value::A(Some(_))",
                "Record { nested: Some(_) }",
                "Tuple(Some(_))",
                "(_left, _right)",
                "Some(_)"
            ],
        ),
        4
    );
}

#[test]
fn queries_the_first_or_alternative_and_reports_the_whole_or_pattern() {
    let source = "enum Value { A, B } fn f(value: &Value) { if let Value::B | Value::A = value {} }";
    let sites = sites(source);
    let evidence = facts(&sites, source, &["Value::B"]);
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let candidate = sites.iter().find_map(|site| site.check(&evidence));
    let Some(candidate) = candidate else {
        assert!(false);
        return;
    };
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .text()
            .slice(candidate.range)
            .to_string(),
        "Value::B | Value::A"
    );
}

#[test]
fn does_not_create_sites_for_for_patterns_or_macros() {
    let source = "\
        const VALUES: &[Option<i32>] = &[];\
        const VALUE: &Option<i32> = &None;\
        macro_rules! check { ($value:expr) => { match $value { Some(_) => (), _ => () } } }\
        fn f() {\
            for Some(_) in VALUES {}\
            check!(VALUE);\
        }\
    ";
    assert!(sites(source).is_empty());
}

#[test]
fn only_written_pattern_adjustment_evidence_can_report() {
    let parsed = SourceFile::parse(
        "fn f(value: &Option<i32>) { match *value { Some(_) => (), _ => () } }",
        Edition::Edition2024,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    let facts = Facts::default();
    assert_eq!(sites.len(), 1);
    assert!(sites.iter().all(|site| site.check(&facts).is_none()));
}
