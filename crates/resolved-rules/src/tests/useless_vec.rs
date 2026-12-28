use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

fn site(body: &str) -> Option<crate::vector::Site> {
    let source = format!("fn check() {{ {body} }}");
    SourceFile::parse(&source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node))
}

#[test]
fn written_shape_requires_semantic_confirmation() -> Result<(), &'static str> {
    let candidate = site("take_slice(&vec![5]);").ok_or("missing candidate")?;
    assert!(candidate.asks().next().is_some());
    assert!(candidate.check(&Facts::default()).is_none());
    assert!(site("take_vec(custom![5]);").is_none());
    assert!(site("let _ = vec![1, 2][0];").is_none());
    assert!(site("for item in vec![1, 2] {}").is_some());
    Ok(())
}
