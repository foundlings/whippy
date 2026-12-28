use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn finds_reference_definitions_inside_list_items_and_quotes()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "/// - [inside]: destination\n/// > [quoted]: destination\n/// [outside]: destination\nfn f() {}";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let Some(document) = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| crate::documentation::Document::lower(&node))
    else {
        return Err("written docs missing".into());
    };
    let mut candidates = Vec::new();
    super::check(
        &crate::doc_markup::Markup::lower(&document),
        &mut candidates,
    );
    assert_eq!(candidates.len(), 2);
    let spans: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| {
            source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
        })
        .collect();
    assert_eq!(
        spans,
        ["[inside]", "[quoted]"]
    );
    Ok(())
}
