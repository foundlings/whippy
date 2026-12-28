use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn written_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let source = r##"trait T {
            #[inline] fn plain();
            #[inline(always)] fn always();
            #[inline(never)] fn never();
            #[inline] fn defined() {}
        }
        #[inline] fn defined() {}
        unsafe extern "C" { #[inline] fn foreign(); }"##;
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
            r##"#[inline]"##,
            r##"#[inline(always)]"##,
            r##"#[inline(never)]"##
        ]
    );
    Ok(())
}
