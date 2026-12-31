use ra_ap_syntax::{AstNode, Edition, SourceFile, TextSize};

#[test]
fn lowers_every_marked_inline_pub_crate_site() -> Result<(), &'static str> {
    let source = include_str!("../../../../corpus/typed/redundant_pub_crate.rs");
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let root = parsed.tree();
    let sites: Vec<_> = root
        .syntax()
        .descendants()
        .flat_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(source.matches("// lint").count(), 18);
    for (line_number, line) in source.lines().enumerate() {
        if !line.contains("// lint") {
            continue;
        }
        let column = line.find("pub(crate)").ok_or("missing visibility")?;
        let offset = source
            .lines()
            .take(line_number)
            .map(|previous| previous.len() + 1)
            .sum::<usize>()
            + column;
        let offset = u32::try_from(offset).map_err(|_| "invalid offset")?;
        assert!(
            sites
                .iter()
                .any(|site| site.range.start() == TextSize::from(offset))
        );
    }
    Ok(())
}

#[test]
fn spaced_visibility_is_checked_only_on_module_items() {
    let source = "mod parent {
        struct Item;
        impl Item { pub(crate) fn associated() {} }
        pub ( crate ) fn spaced() {}
    }";
    let tree = SourceFile::parse(source, Edition::CURRENT).tree();
    let ranges = tree
        .syntax()
        .descendants()
        .flat_map(|node| super::Site::lower(&node))
        .map(|site| tree.syntax().text().slice(site.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(ranges, ["pub ( crate ) fn spaced"]);
}
