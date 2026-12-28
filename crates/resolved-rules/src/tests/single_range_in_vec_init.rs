use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn accepts_single_range_arrays_and_vec_macros() {
    let source = SourceFile::parse(
        "fn run() { let _ = [0..3]; let _ = vec![0..3]; let _ = vec![0..3, 3..5]; }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
}
