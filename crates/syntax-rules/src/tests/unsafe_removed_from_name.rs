use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_flat_and_nested_aliases_and_keeps_other_imports_quiet()
-> Result<(), Box<dyn std::error::Error>> {
    let source = concat!(
        "use api::UnsafeCell as Cell; ",
        "use api::{UnsafeItem as First, UnsafeItem as Second}; ",
        "use api::{inner::{UnsafeValue as Nested, UnsafeValue as StillUnsafe}}; ",
        "use api::RefCell as SafeCell; use api::Unsafe as _;",
    );
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(findings.len(), 4);
    let (finding, _) = findings
        .first()
        .ok_or_else(|| std::io::Error::other("expected findings"))?;
    assert_eq!(
        source.get(std::ops::Range::<usize>::from(finding.range)),
        Some("use api::UnsafeCell as Cell;")
    );
    Ok(())
}
