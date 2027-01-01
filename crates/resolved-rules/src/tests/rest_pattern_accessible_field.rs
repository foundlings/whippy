use super::check;
use crate::unnecessary_rest_pattern::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Ask, Fact, Facts, Provenance, RecordFields, Span, Want};

fn facts(site: &Site, answer: RecordFields) -> Facts {
    Facts::from([Fact { ask: Ask { span: Span { start: site.range.start().into(), end: site.range.end().into() }, want: Want::RecordFields }, provenance: Provenance::Source, answer: Answer::RecordFields(answer) }])
}

#[test]
fn replaces_rest_in_declared_order() {
    let source = SourceFile::parse("struct Data { z: i32, a: i32 } fn f(d: Data) { let Data { .. } = d; }", Edition::Edition2024);
    let site = source.tree().syntax().descendants().find_map(|node| Site::lower(&node)).expect("record pattern");
    let (_, edit) = check(&site, &facts(&site, RecordFields::Missing(vec!["z".into(), "a".into()]))).expect("finding");
    assert_eq!(edit.replacement, "z: _, a: _");
}

#[test]
fn inserts_before_retained_rest() {
    let source = SourceFile::parse("struct Data { z: i32, hidden: i32 } fn f(d: Data) { let Data { .. } = d; }", Edition::Edition2024);
    let site = source.tree().syntax().descendants().find_map(|node| Site::lower(&node)).expect("record pattern");
    let (_, edit) = check(&site, &facts(&site, RecordFields::MissingWithRest(vec!["z".into()]))).expect("finding");
    assert_eq!(edit.range.is_empty(), true);
    assert_eq!(edit.replacement, "z: _, ");
}
