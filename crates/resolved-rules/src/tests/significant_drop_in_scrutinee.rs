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
