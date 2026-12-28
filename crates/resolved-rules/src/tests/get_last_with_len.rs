use super::Site;
use ra_ap_syntax::{ast, AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

fn written(text: &str) -> Option<String> {
    let tree = SourceFile::parse(&format!("fn test() {{ {text} }}"), Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&ast::MethodCallExpr::cast(node.clone())?, &node))?;
    assert!(site.check(&Facts::default()).is_none());
    Some(tree.syntax().text().slice(site.range).to_string())
}

#[test]
fn recognizes_only_the_written_candidate_shape() {
    assert_eq!(
        written("let _ = data.items.get(data.items.len() - 1);").as_deref(),
        Some("data.items.get(data.items.len() - 1)")
    );
    assert!(written("let _ = make().get(make().len() - 1);").is_none());
}
