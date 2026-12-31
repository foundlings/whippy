use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn finds_only_out_of_line_special_names_directly_in_the_source_file() -> Result<(), &'static str> {
    let text = "mod lib;\nmod main;\nmod ordinary;\nmod inline { mod lib {} }\nmod outer;\n";
    let tree = SourceFile::parse(text, Edition::CURRENT).tree();
    let candidates = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 2);
    for (candidate, expected) in candidates.iter().zip(["mod lib;", "mod main;"]) {
        let start = usize::from(candidate.range.start());
        let Some(actual) = text.get(start..start + expected.len()) else {
            return Err("candidate range is outside source text");
        };
        assert_eq!(actual, expected);
    }
    Ok(())
}

#[test]
fn excludes_path_overrides() {
    let text = "#[path = \"special.rs\"] mod lib;\n";
    let tree = SourceFile::parse(text, Edition::CURRENT).tree();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .next()
            .is_none()
    );
}
