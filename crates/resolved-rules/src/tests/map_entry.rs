use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn distinguishes_direct_insertion_from_lazy_local_initialization() {
    let source = SourceFile::parse(
        "fn run(map: &mut HashMap<i32, i32>, key: i32) { if !map.contains_key(&key) { map.insert(key, 1); } if !map.contains_key(&key) { let value = 2; map.insert(key, value); } }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::IfExpr::cast(node).and_then(|branch| Site::lower(&branch)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert_eq!(
        sites
            .iter()
            .filter_map(|site| site.replacement(&whippy_evidence::Facts::default()))
            .collect::<Vec<_>>(),
        [
            "map.entry(key).or_insert(1);",
            "map.entry(key).or_insert_with(|| { let value = 2; value });"
        ]
    );
}

#[test]
fn entry_edit_requires_independent_insertions() {
    let source = SourceFile::parse(
        r#"fn run() {
            if m.contains_key(&k) { m.insert(k, v); } else { log(); }
            if m.contains_key(&k) { m.insert(k, v); m.insert(k, w); } else { log(); }
            if m.contains_key(&k) { m.insert(k, m.len()); } else { log(); }
            if m.contains_key(&k) { m.insert(k, e); } else { log(); }
            if m.contains_key(&k) { m.insert(k, v); } else { inspect(k); }
            if m.contains_key(&k) { let m = other; m.insert(k, v); } else { log(); }
        }"#,
        Edition::Edition2024,
    );
    let edits = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| {
            Site::lower(&branch)?
                .replacement(&whippy_evidence::Facts::default())
                .map(std::borrow::Cow::into_owned)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        edits,
        [
            "if let std::collections::hash_map::Entry::Occupied(mut e) = m.entry(k) { e.insert(v); } else { log(); }"
        ]
    );
}
