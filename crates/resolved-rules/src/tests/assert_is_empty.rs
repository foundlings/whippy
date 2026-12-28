use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

fn written(text: &str) -> Option<String> {
    let tree = SourceFile::parse(&format!("fn test() {{ {text} }}"), Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))?;
    assert!(site.check(&Facts::default()).is_none());
    Some(tree.syntax().text().slice(site.range).to_string())
}

#[test]
fn recognizes_only_the_written_candidate_shape() {
    assert_eq!(
        written("assert!(items.is_empty());").as_deref(),
        Some("assert!(items.is_empty())")
    );
    assert!(written("assert!(ready);").is_none());
}
