use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn compares_direct_written_paths_and_skips_conditional_modules() {
    let source = "#[path = \"shared.rs\"] mod first;\n#[path = \"./shared.rs\"] mod second;\n#[cfg(unix)] #[path = \"shared.rs\"] mod platform;";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let mut candidates = Vec::new();
    let root = parsed.tree().syntax().clone();
    super::check(&root, &mut candidates);
    for list in root
        .descendants()
        .filter(|node| ast::ItemList::can_cast(node.kind()))
    {
        super::check(&list, &mut candidates);
    }
    assert_eq!(candidates.len(), 2);
    let starts: Vec<_> = candidates
        .iter()
        .map(|c| usize::from(c.range.start()))
        .collect();
    assert_eq!(starts.first(), Some(&0_usize));
    assert_eq!(
        starts.last().copied(),
        source.find("#[path = \"./shared.rs\"]")
    );
}
