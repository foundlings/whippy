use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_renamed_unsafe_names_and_keeps_other_imports_quiet()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "use api::UnsafeCell as Cell; use api::RefCell as SafeCell; use api::Unsafe as _;";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(findings.len(), 1);
    let finding = findings.first().ok_or_else(|| {
        std::io::Error::other("expected one finding after checking the finding count")
    })?;
    assert_eq!(
        source.get(std::ops::Range::<usize>::from(finding.range)),
        Some("use api::UnsafeCell as Cell;")
    );
    Ok(())
}
