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
    let _edits = super::check(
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
    let _edits = super::check(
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
    let _edits = super::check(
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
fn returns_exact_ordered_and_unordered_indentation_insertions()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "/// - unordered item\n/// continuation\n/// 1. ordered item\n/// continuation\n/**\n1. block ordered item\nblock continuation\n*/\nfn f() {}";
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
    let edits = super::check(
        &crate::doc_markup::Markup::lower(&document),
        &mut candidates,
    );
    let expected = ["  ", "   ", "   "];
    let actual: Vec<_> = edits.iter().map(|edit| edit.replacement.as_str()).collect();
    assert_eq!(actual, expected);
    for edit in edits {
        assert_eq!(edit.insertion.len(), 0.into());
        assert_eq!(
            source.get(usize::from(edit.insertion.start())..usize::from(edit.insertion.end())),
            Some("")
        );
        assert!(
            candidates
                .iter()
                .any(|candidate| candidate.range == edit.candidate)
        );
    }
    Ok(())
}

#[test]
fn inserts_after_existing_partial_indentation() -> Result<(), Box<dyn std::error::Error>> {
    let source = "#![warn(clippy::doc_lazy_continuation)]\n/// - An unordered item.\n///  One space before this continuation.\n/// Two lines in the same item.\n///\n/// 2. An ordered item.\n///   Two spaces before this continuation.\n/// A fully unindented continuation.\npub fn doc() {}\n\n/**\n- An unordered item.\n One space before this continuation.\nTwo lines in the same item.\n\n2. An ordered item.\n  Two spaces before this continuation.\nA fully unindented continuation.\n*/\npub fn block() {}\n";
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
    let edits = super::check(
        &crate::doc_markup::Markup::lower(&document),
        &mut candidates,
    );
    let expected = [
        (3, 6, " "),
        (4, 5, "  "),
        (7, 7, " "),
        (8, 5, "   "),
        (13, 2, " "),
        (14, 1, "  "),
        (17, 3, " "),
        (18, 1, "   "),
    ];
    let mut actual = Vec::new();
    for edit in &edits {
        let offset = usize::from(edit.insertion.start());
        let Some(before) = source.get(..offset) else {
            return Err("insertion offset missing".into());
        };
        let line = before.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let column = before.rsplit('\n').next().map_or(1, |text| text.len() + 1);
        actual.push((line, column, edit.replacement.as_str()));
    }
    assert_eq!(actual, expected);
    Ok(())
}
