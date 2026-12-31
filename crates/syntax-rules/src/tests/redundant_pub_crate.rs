use ra_ap_syntax::{Edition, SourceFile, TextSize};

#[test]
fn lowers_every_marked_inline_pub_crate_site() {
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
        let Some(column) = line.find("pub(crate)") else {
            continue;
        };
        let offset = source
            .lines()
            .take(line_number)
            .map(|previous| previous.len() + 1)
            .sum::<usize>()
            + column;
        let Ok(offset) = u32::try_from(offset) else {
            continue;
        };
        assert!(sites.iter().any(|site| site.range.start() == TextSize::from(offset)));
    }
}
