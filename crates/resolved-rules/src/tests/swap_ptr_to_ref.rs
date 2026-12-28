use ra_ap_syntax::{AstNode, Edition, SourceFile};
#[test]
fn selects_written_swap_calls() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f(p: *mut u8, v: &mut u8) { std::mem::swap(&mut *p, v); }",
        Edition::Edition2024,
    )
    .tree();
    let count = tree
        .syntax()
        .descendants()
        .filter(|node| super::lower(node).is_some())
        .count();
    if count == 1 {
        Ok(())
    } else {
        Err("expected one swap site")
    }
}
