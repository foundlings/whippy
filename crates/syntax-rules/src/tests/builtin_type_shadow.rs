use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn matches_primitive_names_only_on_type_parameters() -> Result<(), Box<dyn std::error::Error>> {
    let source = "struct Item<f32, T> { value: T } fn local(u8: u8) {}";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings
            .first()
            .and_then(|finding| source.get(std::ops::Range::<usize>::from(finding.range))),
        Some("f32")
    );
    Ok(())
}
