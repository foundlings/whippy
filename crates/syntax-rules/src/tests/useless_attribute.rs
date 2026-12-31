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

#[test]
fn extern_crate_lint_levels_and_clippy_cfg_payloads() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"#[allow(dead_code)] extern crate core as base;
#[allow(unused_extern_crates)] extern crate core as exempt;
#[allow(unused_imports)] #[macro_use] extern crate core as macro_base;
#[cfg_attr(clippy, allow(dead_code))] extern crate core as conditional;
#[cfg_attr(unix, allow(dead_code))] extern crate core as inactive;
#[allow(dead_code)] fn ordinary() {}
#[allow(unused_imports)] use std::fmt;"#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let direct: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Attr::cast)
        .filter_map(|attr| super::check(&attr))
        .collect();
    let external = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::ExternCrate::cast)
        .find(|item| item.syntax().text().to_string().contains("conditional"))
        .ok_or("conditional extern crate")?;
    let facts = crate::attribute_facts::Item::lower(external.syntax())
        .ok_or("conditional extern crate facts")?;
    let inactive = super::check_active(facts.kind, facts.active(|_| false));
    let conditional = super::check_active(facts.kind, facts.active(|_| true));
    let direct_text: Vec<_> = direct
        .iter()
        .map(|candidate| {
            source
                .get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
                .ok_or("direct candidate span")
        })
        .collect::<Result<_, _>>()?;
    let conditional_text: Vec<_> = conditional
        .iter()
        .map(|candidate| {
            source
                .get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
                .ok_or("conditional candidate span")
        })
        .collect::<Result<_, _>>()?;
    assert_eq!(direct_text, ["#[allow(dead_code)]"]);
    assert!(inactive.is_empty());
    assert_eq!(conditional_text, ["#[cfg_attr(clippy, allow(dead_code))]"]);
    Ok(())
}
