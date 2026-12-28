use crate::{
    doc_contract::{Headings, Safety, SafetyContract, Subject},
    doc_markup::Markup,
    documentation::Document,
};
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn ignores_heading_like_text_in_code_and_accepts_setext() {
    let tree = SourceFile::parse(
        "/// ```text\n/// # Safety\n/// ```\nunsafe trait Missing {}\n/// Implementation Safety\n/// =====================\nunsafe trait Complete {}",
        Edition::CURRENT,
    )
    .tree();
    let matches: Vec<_> = tree
        .syntax()
        .descendants()
        .filter(|node| ast::Trait::can_cast(node.kind()))
        .filter_map(|node| {
            let markup = Document::lower(&node)?;
            let headings = Headings::lower(&markup, &Markup::lower(&markup));
            super::check(SafetyContract::new(
                &node,
                &headings,
                Subject::Trait(Safety::Unsafe),
            )?)
        })
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(matches, ["unsafe trait Missing {}"]);
}
