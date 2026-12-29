use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_unit_default_call_and_skips_other_defaults() -> Result<(), Box<dyn std::error::Error>>
{
    let source = "#[derive(Default)] struct Unit; struct Record(u8); impl Unit { fn make() -> Self { Self::default() } } impl Record { fn make() -> Self { Self::default() } }";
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
        source.get(std::ops::Range::<usize>::from(
            findings.first().ok_or("missing finding")?.range
        )),
        Some("Self::default()")
    );
    Ok(())
}
