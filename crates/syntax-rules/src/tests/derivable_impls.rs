use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_nontrivial_default_body_and_local_default_trait() -> Result<(), Box<dyn std::error::Error>>
{
    let source = "struct Settings { active: bool, count: u8 } impl Default for Settings { fn default() -> Self { Self { active: false, count: 0 } } } mod local { trait Default { fn default() -> Self; } struct Value; impl Default for Value { fn default() -> Self { Self } } }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(findings.len(), 1);
    Ok(())
}

#[test]
fn recognizes_scoped_msrv_on_enum_default_impl() -> Result<(), Box<dyn std::error::Error>> {
    let source = "enum State { Ready } #[clippy::msrv = \"1.62\"] impl Default for State { fn default() -> Self { Self::Ready } }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(findings.len(), 1);
    Ok(())
}

#[test]
fn keeps_struct_and_unrelated_attributed_impls_out() -> Result<(), Box<dyn std::error::Error>> {
    let source = "struct Settings { enabled: bool } #[clippy::msrv = \"1.62\"] impl Default for Settings { fn default() -> Self { Self { enabled: false } } } enum State { Ready } #[allow(dead_code)] impl Default for State { fn default() -> Self { Self::Ready } }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    assert!(findings.is_empty());
    Ok(())
}
