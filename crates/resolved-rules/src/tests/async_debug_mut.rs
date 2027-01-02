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

#[test]
fn lowers_empty_inherent_mutable_receiver() {
    let source = SourceFile::parse(
        "struct Record; impl Record { fn clear(&mut self) {} }",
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
    assert_eq!(
        source.syntax().text().slice(site.range).to_string(),
        "&mut self"
    );
}

#[test]
fn lowers_async_inherent_receiver_and_sibling_parameters() {
    let source = SourceFile::parse(
        "struct Record { value: u32 } impl Record { async fn update(&mut self, used: &mut i32, unused: &mut u32) { async { *used += 1; }.await; } async fn update_field(&mut self, used: &mut i32, unused: &mut u32) { async { self.value += 1; *used += 1; }.await; } }",
        Edition::CURRENT,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .flat_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 6);
    assert_eq!(
        sites
            .iter()
            .map(|site| source.syntax().text().slice(site.range).to_string())
            .filter(|written| written == "&mut self")
            .count(),
        2
    );
}

#[test]
fn excludes_trait_methods_from_receiver_cases() {
    let source = SourceFile::parse(
        "trait Record { fn clear(&mut self); } struct Item; impl Record for Item { fn clear(&mut self) {} }",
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
