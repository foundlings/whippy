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
    let candidate = site("let mut v = Vec::with_capacity(2); v.push(1); v.push(2);")
        .ok_or("missing candidate")?;
    assert!(candidate.asks().next().is_some());
    assert!(candidate.check(&Facts::default()).is_none());
    assert!(site("let mut v = Vec::new(); v.push(1); v.extend([2]);").is_none());
    Ok(())
}
