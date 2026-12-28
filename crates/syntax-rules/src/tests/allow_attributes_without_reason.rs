use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn written_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let source = r##"#![allow(unused)]
        #[allow(unused, reason = r#"literal"#,)] fn justified() {}
        #[expect(unused, reason = "here")] fn expected() {}
        #[expect(clippy::reason)] fn lookalike() {}
        #[allow(unused)] fn unjustified() {}
        #[warn(unused)] fn warning() {}
        #[clippy::msrv = "1.80"] mod old { #[allow(unused)] fn f() {} }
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
    assert_eq!(
        sites,
        [
            r##"#![allow(unused)]"##,
            r##"#[expect(clippy::reason)]"##,
            r##"#[allow(unused)]"##
        ]
    );
    Ok(())
}
