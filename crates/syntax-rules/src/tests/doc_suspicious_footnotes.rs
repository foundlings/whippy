use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn definitions_can_follow_use_and_span_fragments() {
    let parsed = SourceFile::parse(
        "/// Valid[^2], missing[^1], named[^other], code `[^6]`, escaped\\[^8].\n/// [site](https://example.test/[^4]), <https://example.test/[^5]>.\n///\n#[doc = \"[^2]: Defined.\"]\nfn f() {}",
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let mut findings = Vec::new();
    for document in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
    {
        super::check(&super::Markup::lower(&document), &mut findings);
    }
    let spans: Vec<_> = findings
        .into_iter()
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(spans, ["[^1]"]);
}

#[test]
fn preserves_raw_and_escaped_attribute_source_spans() {
    let parsed = SourceFile::parse(
        r####"#[doc = r#"Raw missing [^1]."#]
#[doc = r#"Resolved [^2]."#]
#[doc = r#"[^2]: Defined in a different attribute."#]
#[doc = "Café resolved [^3].\n\n[^3]: Defined after the escape.\n\nRaw missing [^4]."]
pub fn fragments() {}
"####,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let mut findings = Vec::new();
    for document in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
    {
        super::check(
            &crate::doc_markup::Markup::lower_for_footnotes(&document),
            &mut findings,
        );
    }
    let spans: Vec<_> = findings
        .into_iter()
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            r##"r#"Raw missing [^1]."#"##,
            r##""Café resolved [^3].\n\n[^3]: Defined after the escape.\n\nRaw missing [^4].""##,
        ]
    );
}
