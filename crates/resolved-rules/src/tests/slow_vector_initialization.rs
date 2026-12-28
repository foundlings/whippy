use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

fn site(body: &str) -> Option<crate::vector::Site> {
    let source = format!("fn check() {{ {body} }}");
    SourceFile::parse(&source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| crate::vector::initializations(&node).find_map(|init| super::lower(&init)))
}

#[test]
fn written_shape_requires_semantic_confirmation() -> Result<(), &'static str> {
    let candidate = site("let mut v = Vec::with_capacity(n - 1); v.resize(n - 1, 0);")
        .ok_or("missing candidate")?;
    assert!(candidate.asks().next().is_some());
    assert!(candidate.check(&Facts::default()).is_none());
    assert!(site("let mut v = Vec::with_capacity(n); v.resize(n - 1, 0);").is_none());
    Ok(())
}
