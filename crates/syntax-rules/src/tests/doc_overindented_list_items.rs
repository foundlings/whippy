use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_continuation_indentation_without_treating_fences_as_list_text()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "/// 🧭 prefix\n/// - item\n///      continuation\n///   aligned\nfn f() {}";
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
    assert_eq!(candidates.len(), 1);
    let Some(candidate) = candidates.first() else {
        return Err("candidate missing".into());
    };
    assert_eq!(
        source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end())),
        Some("     continuation")
    );
    Ok(())
}
