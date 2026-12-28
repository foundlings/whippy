use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn written_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let source = r##"#![allow(unused)]
        #[allow(unused)] fn example() {}
        #[expect(unused)] fn predicted() {}
        #[clippy::msrv = "1.80"] mod old { #[allow(unused)] fn f() {} }
        #[clippy::msrv = "1.81"] mod new { #[allow(unused)] fn f() {} }
        #[cfg_attr(all(), allow(unused))] fn generated() {}"##;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Attr::cast)
        .filter_map(|attr| check(&attr))
        .map(|site| {
            source
                .get(std::ops::Range::<usize>::from(site.range))
                .ok_or("span")
        })
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(sites, [r##"allow"##, r##"allow"##]);
    Ok(())
}
