use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn restricts_findings_to_effectively_public_written_first_paragraphs() {
    let text = "word ".repeat(24);
    let parsed = SourceFile::parse(
        &format!(
            "/// {text}\n/// {text}\npub fn f() {{}}\n\
             /// {text}\n///\n/// {text}\npub fn split() {{}}\n\
             mod hidden {{\n/// {text}\n/// {text}\npub fn hidden() {{}}\n}}"
        ),
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let findings: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| {
            let doc = crate::documentation::Document::lower(&node)?;
            super::check(&node, &super::Markup::lower(&doc))
        })
        .map(|hit| usize::from(hit.range.start()))
        .collect();
    assert_eq!(findings, [0]);
}
