use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn only_reports_unrelated_lints_on_use_items() -> Result<(), Box<dyn std::error::Error>> {
    let source = "#[allow(unused_variables)] use std::fmt;\n#[allow(unused_imports)] use std::io;\n#[allow(unused_variables)] fn f() {}";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let ranges: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Attr::cast)
        .filter_map(|attr| super::check(&attr))
        .map(|candidate| candidate.range)
        .collect();
    let [range] = ranges.as_slice() else {
        return Err("expected one candidate".into());
    };
    assert_eq!(
        source.get(usize::from(range.start())..usize::from(range.end())),
        Some("#[allow(unused_variables)]")
    );
    Ok(())
}
