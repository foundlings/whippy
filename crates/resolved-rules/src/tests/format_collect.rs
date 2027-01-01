use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};
use whippy_levels::Level;

#[test]
fn lowers_only_map_closures_ending_in_format_macros() {
    let source = SourceFile::parse(
        r#"
fn accepted(values: &[u8]) {
    let _: String = values.iter().map(|value| format!("{value}")).collect();
    let _ = values.iter().map(|value| {{ format!("{value:x}") }}).collect::<String>();
    let _: String = values.iter().map(|value| { let copy = *value; std::format!("{copy}") }).collect();
}
fn rejected(values: &[u8]) {
    let _: Vec<_> = values.iter().map(|value| format!("{value}")).collect();
    let _: String = values.iter().map(|value| value.to_string()).collect();
    let _: String = values.iter().filter_map(|value| Some(format!("{value}"))).collect();
    macro_rules! render { ($value:expr) => { format!("{}", $value) }; }
    let _: String = values.iter().map(|value| render!(value)).collect();
    macro_rules! format { ($value:expr) => { $value }; }
    let _: String = values.iter().map(|value| format!(value)).collect();
}
"#,
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 5);
    assert!(
        sites
            .iter()
            .all(|site| site.ask().want == Want::FormatToString)
    );
    assert!(sites.iter().all(|site| !site.range.is_empty()));
    assert_eq!(super::LINT.default, Level::Allow);
}

#[test]
fn reports_only_confirmed_standard_format_string_results() {
    let source = SourceFile::parse(
        "fn f(values: &[u8]) { let _: String = values.iter().map(|value| format!(\"{value}\")).collect(); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    for site in sites {
        let ask = site.ask();
        let supported: Facts = [Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]
        .into_iter()
        .collect();
        let candidate = site.check(&supported);
        assert!(candidate.is_some_and(|candidate| candidate.range == site.range));
        let rejected: Facts = [Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(false),
        }]
        .into_iter()
        .collect();
        assert!(site.check(&rejected).is_none());
    }
}
