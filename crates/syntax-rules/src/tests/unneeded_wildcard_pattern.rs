use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| {
            let mut candidates = Vec::new();
            let record = super::check(&node, &mut candidates);
            !candidates.is_empty() || record.is_some()
        })
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers("fn sample((_, .., tail): (u8, u8, u8)) {}"));
    assert!(!lowers("fn sample((_, middle, ..): (u8, u8, u8)) {}"));
}
