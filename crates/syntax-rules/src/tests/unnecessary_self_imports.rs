use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_single_self_leaves_with_or_without_aliases() {
    let file = SourceFile::parse(
        concat!(
            "#[doc(hidden)] pub use scope::{self as renamed};",
            "use root::{first::{self}, second::{self, Member}, third::{nested::{self as other}}};",
            "use root::fourth::{self, *}; use root::last::*;",
        ),
        Edition::Edition2024,
    );
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let spans: Vec<_> = candidates
        .into_iter()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "pub use scope::{self as renamed};",
            "first::{self}",
            "nested::{self as other}",
        ]
    );
}
