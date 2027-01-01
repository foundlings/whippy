use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn lowers_written_record_rest_and_removes_only_the_rest_token() {
    let source = "struct Point { x: u8, y: u8 } fn check(p: Point) { let Point { x, y, .. } = p; }";
    let sites = sites(source);
    assert_eq!(sites.len(), 1);
    let Some(site) = sites.first() else {
        return;
    };
    let edit = &site.edit;
    assert_eq!(
        source.get(usize::from(edit.range.start())..usize::from(edit.range.end())),
        Some("..")
    );
}

#[test]
fn asks_for_resolved_redundancy_before_reporting() {
    let source = "struct Point { x: u8, y: u8 } fn check(p: Point) { let Point { x, y, .. } = p; }";
    let sites = sites(source);
    let ask = sites.first().map(Site::ask);
    assert!(ask.is_some_and(|ask| ask.want == Want::RecordFields));
    if let (Some(site), Some(ask)) = (sites.first(), ask) {
        assert!(site.check(&Facts::default()).is_none());
        let facts = [Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::RecordFields(whippy_evidence::RecordFields::Required),
        }]
        .into_iter()
        .collect::<Facts>();
        assert!(site.check(&facts).is_none());
    }
}

#[test]
fn excludes_record_patterns_inside_macro_bodies() {
    let source = "macro_rules! m { ($value:expr) => { let Point { x, y, .. } = $value; } } struct Point { x: u8, y: u8 }";
    assert!(sites(source).is_empty());
}

#[test]
fn lowers_non_exhaustive_empty_and_aliased_record_patterns() {
    let source = "#[non_exhaustive] struct Local { value: u8 } enum Shape { Dot {} } type Alias = Local; fn check(value: Local, alias: Alias, shape: Shape) { let Local { value, .. } = value; let Alias { .. } = alias; let Shape::Dot { .. } = shape; }";
    assert_eq!(sites(source).len(), 3);
}
