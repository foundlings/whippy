use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_unindented_continuation_and_keeps_blank_paragraphs_quiet()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "/// 🧵 prefix\n/// - item\n/// continuation\n///\n/// - separate\n///   continuation\nfn f() {}";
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
        Some("continuation")
    );
    Ok(())
}

#[test]
fn reports_each_consecutive_unindented_continuation() -> Result<(), Box<dyn std::error::Error>> {
    let source = "/// - An item with a long description.\n/// First unindented continuation.\n/// Second unindented continuation.\n/// Third unindented continuation.\nfn f() {}";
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
    let expected = [
        "First unindented continuation.",
        "Second unindented continuation.",
        "Third unindented continuation.",
    ];
    let actual: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| {
            source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
        })
        .collect();
    assert_eq!(actual, expected);
    Ok(())
}

#[test]
fn reports_each_consecutive_block_doc_continuation() -> Result<(), Box<dyn std::error::Error>> {
    let source = "/**\n * - An item with a long description.\n * First unindented continuation.\n * Second unindented continuation.\n * Third unindented continuation.\n */\nfn f() {}";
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
    let expected = [
        "First unindented continuation.",
        "Second unindented continuation.",
        "Third unindented continuation.",
    ];
    let actual: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| {
            source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
        })
        .collect();
    assert_eq!(actual, expected);
    Ok(())
}
