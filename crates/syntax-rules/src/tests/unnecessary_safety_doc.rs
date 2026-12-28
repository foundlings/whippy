use crate::{
    doc_contract::{Headings, Safety, SafetyContract, Subject},
    doc_markup::Markup,
    documentation::Document,
};
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn safety_headings_are_not_plain_prose_or_inline_code() {
    let source = concat!(
        "/// Safety notes without a section.\nfn plain() {}\n",
        "/// # `Safety`\nfn code() {}\n",
        "/// ### **SAFETY** ###\nfn redundant() {}\n",
        "#[doc = \"Other text.\\n\\n# Safety\"]\nfn escaped() {}\n",
    );
    let tree = SourceFile::parse(source, Edition::CURRENT).tree();
    let matches: Vec<_> = tree
        .syntax()
        .descendants()
        .filter(|node| ast::Fn::can_cast(node.kind()))
        .filter_map(|node| {
            let doc = Document::lower(&node)?;
            let headings = Headings::lower(&doc, &Markup::lower(&doc));
            super::check(SafetyContract::new(
                &node,
                &headings,
                Subject::Function(Safety::Safe),
            )?)
        })
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(matches, ["fn redundant() {}", "fn escaped() {}"]);
}
