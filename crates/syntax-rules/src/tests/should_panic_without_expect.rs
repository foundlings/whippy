use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn written_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let source = r##"#[test] #[should_panic] fn absent() {}
        #[test] #[should_panic = ""] fn empty() {}
        #[test] #[should_panic(expected = "error")] fn reason() {}
        #[test] #[cfg_attr(all(), should_panic)] fn generated() {}
        #[other::should_panic] fn lookalike() {}"##;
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
    assert_eq!(sites, [r##"#[should_panic]"##]);
    Ok(())
}
