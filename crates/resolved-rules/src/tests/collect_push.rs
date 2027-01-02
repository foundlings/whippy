use super::Site;

use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn site(source: &str) -> Option<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

#[test]
fn lowers_adjacent_pushes_and_final_iteration() -> Result<(), &'static str> {
    let source = "fn f(it: impl Iterator<Item=i32>) { let mut v = it.collect::<Vec<_>>(); v.push(1); v.into_iter().map(|x| x).collect::<Vec<_>>() }";
    let found = site(source).ok_or("missing site")?;
    assert_eq!(found.ask().want, Want::CollectPush);
    Ok(())
}

#[test]
fn front_push_order_matches_native_and_clippy_modes() -> Result<(), &'static str> {
    let source = "fn f(it: impl Iterator<Item=i32>) { let mut v = it.collect::<VecDeque<_>>(); v.push_front(1); v.push_front(2); v.into_iter().collect::<Vec<_>>() }";
    let found = site(source).ok_or("missing site")?;
    let facts: Facts = [Fact {
        ask: found.ask(),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    let (_, native) = found.check(&facts, false).ok_or("missing native edits")?;
    let (_, clippy) = found.check(&facts, true).ok_or("missing clippy edits")?;
    assert_eq!(
        native.last().map(|edit| edit.replacement.as_str()),
        Some("[2, 1].into_iter().chain(it)")
    );
    assert_eq!(
        clippy.last().map(|edit| edit.replacement.as_str()),
        Some("[1, 2].into_iter().chain(it)")
    );
    assert_eq!(native.len(), 4);
    Ok(())
}

#[test]
fn rejects_without_adjacent_mutation_or_iteration() {
    let source = SourceFile::parse(
        "fn f(it: impl Iterator<Item=i32>) { let mut v = it.collect::<Vec<_>>(); v.len(); }",
        Edition::Edition2024,
    );
    assert!(
        !source
            .tree()
            .syntax()
            .descendants()
            .any(|node| Site::lower(&node).is_some())
    );
}
