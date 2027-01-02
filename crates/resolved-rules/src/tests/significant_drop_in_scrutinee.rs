use ra_ap_syntax::{AstNode as _, Edition, SourceFile};

#[test]
fn finds_direct_tuple_and_comparison_match_operands() {
    let parsed = SourceFile::parse(
        "fn f() { match m.lock().unwrap().len() { _ => {} } match (m.lock().unwrap().len(), 1) { _ => {} } match m.lock().unwrap().len() == 1 { _ => {} } }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
}

#[test]
fn lowers_guard_field_assignments_with_clippy_primary_spans() {
    let parsed = SourceFile::parse(
        "fn f() {\n    match lock.lock().unwrap().id = n { _ => {} }\n    match n = lock.lock().unwrap().id { _ => {} }\n    match lock.lock().unwrap().id += 1 { _ => {} }\n    match n += lock.lock().unwrap().id { _ => {} }\n}",
        Edition::Edition2021,
    );
    let source = parsed.tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
    let primaries = sites
        .iter()
        .map(|site| source.syntax().text().slice(site.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        primaries,
        [
            "lock.lock().unwrap().id = n",
            "lock.lock().unwrap().id",
            "lock.lock().unwrap().id += 1",
            "lock.lock().unwrap().id",
        ]
    );
    assert_eq!(
        sites
            .iter()
            .map(|site| site.replacement)
            .collect::<Vec<_>>(),
        ["()", "value", "()", "value"]
    );
    assert_eq!(
        sites
            .iter()
            .map(|site| site.expression.as_str())
            .collect::<Vec<_>>(),
        [
            "lock.lock().unwrap().id = n",
            "lock.lock().unwrap().id",
            "lock.lock().unwrap().id += 1",
            "lock.lock().unwrap().id",
        ]
    );
}
