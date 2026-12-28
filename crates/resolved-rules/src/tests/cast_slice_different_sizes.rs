use ra_ap_syntax::{AstNode, Edition, SourceFile};
#[test]
fn selects_written_pointer_casts() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f(p: *const [u8]) { let _ = p as *const [u16]; }",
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
        Err("expected one cast site")
    }
}
