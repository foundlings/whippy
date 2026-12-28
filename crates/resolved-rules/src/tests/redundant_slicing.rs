use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn recognizes_only_shared_full_slice_ranges() {
    let source = SourceFile::parse(
        "fn run(slice: &[u8]) { let _ = &slice[..]; let _ = &slice[1..]; let _ = &mut [0][..]; let _ = &mut &slice[..]; let _ = (&slice[..]).len(); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    let _ = ast::SourceFile::cast(source.tree().syntax().clone());
}
