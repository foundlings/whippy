use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

fn site(body: &str) -> Option<crate::vector::Site> {
    let source = format!("fn check() {{ {body} }}");
    SourceFile::parse(&source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ra_ap_syntax::ast::MethodCallExpr::cast)
        .find_map(|call| super::lower(&call))
}

#[test]
fn written_shape_requires_semantic_confirmation() -> Result<(), &'static str> {
    let candidate = site("dest.extend(src.drain(..));").ok_or("missing candidate")?;
    assert!(candidate.asks().next().is_some());
    assert!(candidate.check(&Facts::default()).is_none());
    assert!(site("dest.extend(src.iter());").is_none());
    Ok(())
}
