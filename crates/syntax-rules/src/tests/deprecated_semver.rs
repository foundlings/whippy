use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn written_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let source = r##"#[deprecated(since = "later")] fn vague() {}
        #[deprecated(since = "1.2.3-alpha.01")] fn invalid() {}
        #[deprecated(note = "since", since = r"01.2.3")] fn leading_zero() {}
        #[deprecated(since = "1.2.3-rc.1+build.01")] fn version() {}
        #[deprecated(since = "TBD")] fn planned() {}
        #[deprecated(since = "1.2.\x33")] fn escaped() {}
        #[deprecated(note = "since")] fn lookalike() {}"##;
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
            r##"since = "later""##,
            r##"since = "1.2.3-alpha.01""##,
            r##"since = r"01.2.3""##
        ]
    );
    Ok(())
}
