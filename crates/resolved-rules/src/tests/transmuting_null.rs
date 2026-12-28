use ra_ap_syntax::{AstNode, Edition, SourceFile};
#[test]
fn selects_written_transmute_calls() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { unsafe { let _ = std::mem::transmute::<*const u8, &u8>(0 as *const u8); } }",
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
        Err("expected one transmute site")
    }
}
