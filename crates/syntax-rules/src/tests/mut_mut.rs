#![allow(clippy::panic, clippy::indexing_slicing)]

use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn sites(source: &str) -> Vec<super::Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect()
}

#[test]
fn reports_written_expression_and_type_chains_once_with_prefix_edits() {
    let source = "fn fun(x: &mut &mut u32) {}\nfn main() { let mut x = &mut &mut 1u32; let y: &mut &mut u32 = &mut &mut 2; let z: &mut &mut &mut u32 = &mut &mut &mut 3; }";
    let found = sites(source);
    assert_eq!(found.len(), 6);
    let ranges = found
        .iter()
        .map(|site| {
            source
                [usize::from(site.candidate.range.start())..usize::from(site.candidate.range.end())]
                .to_owned()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        ranges,
        [
            "&mut &mut ",
            "&mut &mut ",
            "&mut &mut ",
            "&mut &mut ",
            "&mut &mut &mut ",
            "&mut &mut &mut ",
        ]
    );
    let edits = found
        .iter()
        .map(|site| {
            site.edit.as_ref().map_or_else(String::new, |edit| {
                source[usize::from(edit.range.start())..usize::from(edit.range.end())].to_owned()
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(
        edits,
        [
            "&mut ",
            "&mut ",
            "&mut ",
            "&mut ",
            "&mut &mut ",
            "&mut &mut "
        ]
    );
}

#[test]
fn skips_raw_shared_macro_and_single_mutable_borrows() {
    let source = "fn f(raw: *mut *mut u32, shared: &mut &u32, shared_outer: & &mut u32) { let _ = &mut 1; let _ = & &mut 2; let _ = &mut (*raw); let mut n = 0; let _ = &mut &raw mut n; macro_rules! m { () => { &mut &mut 1 } } let _ = m!(); }";
    assert!(sites(source).is_empty());
}

#[test]
fn keeps_comment_bearing_diagnostics_without_removing_comments() {
    let found = sites("fn f() { let _ = &mut &mut /* retain this */ 1; }");
    assert_eq!(found.len(), 1);
    assert!(found[0].edit.is_none());
}
