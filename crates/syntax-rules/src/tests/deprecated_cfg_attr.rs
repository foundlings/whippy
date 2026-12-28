use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn only_exact_outer_rustfmt_forms_and_supported_versions() {
    let source = r#"
        #![cfg_attr(rustfmt, rustfmt_skip)]
        #[clippy::msrv = "1.30"]
        mod current {
            #[cfg_attr(rustfmt, rustfmt::skip)]
            fn a() {}
        }
        #[cfg_attr(rustfmt, rustfmt_skip)]
        fn b() {}
        #[cfg_attr(rustfmt, rustfmt_skip, allow(dead_code))]
        fn c() {}
        #[cfg_attr(all(rustfmt), rustfmt_skip)]
        fn d() {}
    "#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Attr::cast)
        .filter_map(|attr| super::Site::lower(&attr, &attr.meta()?))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert_eq!(
        sites
            .iter()
            .filter_map(|site| site.check(Some("1.29"), None))
            .count(),
        1
    );
    assert_eq!(
        sites
            .iter()
            .filter_map(|site| site.check(None, Some((1, 30))))
            .count(),
        2
    );
}
