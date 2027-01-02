use super::{LINT, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn lowers_async_mutable_parameters_and_emits_mut_removal() {
    let source = SourceFile::parse(
        "async fn read(x: &mut i32) { println!(\"{:?}\", x); }",
        Edition::CURRENT,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .flat_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    let Some(site) = sites.first() else {
        return;
    };
    let facts = Facts::from_iter([Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]);
    let checked = site.check(&facts);
    assert!(checked.is_some());
    let Some((candidate, edit)) = checked else {
        return;
    };
    assert_eq!(candidate.lint.name, LINT.name);
    assert_eq!(edit.replacement, "");
    assert_eq!(source.syntax().text().slice(edit.range).to_string(), "mut ");
}

#[test]
fn lowers_awaited_async_mutations_for_both_integer_widths() {
    let source = SourceFile::parse(
        "async fn update(a: &mut i32, b: &mut u32) { async { *b += 1; }.await; }",
        Edition::CURRENT,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .flat_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
}

#[test]
fn rejects_non_async_functions_and_multiple_statements() {
    let source = SourceFile::parse(
        "fn sync(x: &mut i32) { async { *x += 1; }.await; } async fn change(x: &mut i32) { async { *x += 1; }.await; let y = 2; } async fn indirect(x: &mut i32) { async { x += 1; }.await; }",
        Edition::CURRENT,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .flat_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert!(sites.is_empty());
}
