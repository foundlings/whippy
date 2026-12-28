use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn separates_written_words_from_links_code_and_escapes() {
    let parsed = SourceFile::parse(
        r"/// Read draw_tile and BufferPool at https://example.org.
          /// `ignored_word` and [WebLink](https://example.org) are fine.
          /// Use graph::Point, draw() and <code>SomeType</code>.
          /// > This quote has SomeType.
          /// A GitHub project can use lowerCamelCase and escape\_word.
          fn f() {}",
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let mut findings = Vec::new();
    for doc in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
    {
        super::check(&super::Markup::lower(&doc), &mut findings);
    }
    let spans: Vec<_> = findings
        .into_iter()
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "draw_tile",
            "BufferPool",
            "https://example.org",
            "graph::Point",
            "draw()"
        ]
    );
}
