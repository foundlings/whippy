#![allow(clippy::panic, clippy::indexing_slicing)]

use super::check;
use ra_ap_syntax::{AstNode, Edition, ast};

fn sites(source: &str) -> Vec<super::Site> {
    let parsed = ast::SourceFile::parse(source, Edition::CURRENT);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ast::Literal::can_cast(node.kind()) || ast::MacroCall::can_cast(node.kind()))
        .filter_map(|node| check(&node))
        .collect()
}

#[test]
fn reports_written_placeholders_as_one_group() {
    let source =
        r#"fn check(item: Option<u8>) { let local = 1; item.expect("{local} {local:?}"); }"#;
    let findings = sites(source);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].primary_spans.len(), 2);
    let text = source;
    for range in &findings[0].primary_spans {
        let Some(span) = text.get(usize::from(range.start())..usize::from(range.end())) else {
            panic!("candidate range must be within the source");
        };
        assert!(span.starts_with('{'));
        assert!(span.ends_with('}'));
    }
}

#[test]
fn follows_clippy_local_name_and_written_source_boundaries() {
    let source = r#"fn check(item: Option<u8>) {
    item.expect("{later}");
    { let later = 1; item.expect("{later}"); }
    let shadow = 2;
    { let shadow = 3; item.expect("{shadow}"); }
    let closure = || { let hidden = 1; item.expect("{hidden}"); };
    item.expect("{hidden}");
    item.expect("{0:?} {:06x}");
    item.expect("{absent:?}");
    item.expect("{0}");
    item.expect("{{later}}");
    format!("{later}");
    let label = 2;
    item.expect("{label:>10}");
}"#;
    let findings = sites(source);
    assert_eq!(findings.len(), 5);
    assert_eq!(
        findings
            .iter()
            .filter(|site| site.primary_spans.len() == 2)
            .count(),
        1
    );
}

#[test]
fn maps_unicode_and_raw_literal_placeholders_to_source_ranges() {
    let source = r###"fn check(item: Option<u8>) { let ш = 1; item.expect(r##"{ш}"##); }"###;
    let findings = sites(source);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].primary_spans.len(), 1);
    let Some(span) = source.get(
        usize::from(findings[0].primary_spans[0].start())
            ..usize::from(findings[0].primary_spans[0].end()),
    ) else {
        panic!("candidate range must be within the source");
    };
    assert_eq!(span, "{ш}");
}

#[test]
fn preserves_assert_condition_but_excludes_format_arguments() {
    let source = r#"fn f() {
        let label = 1;
        assert!("{label}".is_ascii());
        assert!(true, "{label}");
        println!("{label}");
        let _ = "{label:..} {label:?}";
    }"#;
    let found = sites(source);
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|site| site.primary_spans.len() == 1));
}
