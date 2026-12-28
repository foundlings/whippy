use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn requires_written_empty_field_lists() {
    let file = SourceFile::parse(
        "struct A{} struct B(); struct C; struct D{#[cfg(any())] member: u8} struct E<const N: usize> {}",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let ranges: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|result| tree.syntax().text().slice(result.range).to_string())
        .collect();
    assert_eq!(ranges, ["{}", "();", " {}"]);
}
