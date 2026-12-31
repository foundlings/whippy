use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_odd_test_negation_once_per_cfg_attribute() {
    let source = "#[cfg(not(test))] fn a() {} #[cfg(any(not(test), not(not(not(test)))))] fn b() {} #[cfg(not(not(test)))] fn c() {} #[cfg(test)] fn d() {} #[cfg(not(windows))] fn e() {}";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let attrs = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ra_ap_syntax::ast::Attr::cast);
    let found = attrs
        .filter_map(|attr| {
            let meta = attr.meta()?;
            super::check(&meta, attr.syntax().text_range())
        })
        .count();
    assert_eq!(found, 2);
}
