use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn written_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let source = r##"#[inline(always,)] fn value() -> u8 { 7 }
        #[inline(always)] fn empty() {}
        #[inline(always)] fn abandoned() { ::core::unreachable!(); }
        #[inline(always)] fn nested() { { panic!(); } }
        #[inline(always)] fn returning() { return (panic!()); }
        #[inline(always)] fn early() { return; }
        #[inline(never)] fn never() -> u8 { 7 }
        #[other::inline(always)] fn lookalike() -> u8 { 7 }
        trait T { #[inline(always)] fn prototype(); }"##;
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
    assert_eq!(sites, [r##"#[inline(always,)]"##, r##"#[inline(always)]"##]);
    Ok(())
}
