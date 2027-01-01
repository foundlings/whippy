use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Want;

#[test]
fn lowers_as_casts_and_explicit_pointer_cast_methods_only() {
    let text = "fn f(a: *const u8, b: *mut u16) { let _ = a as *const u32; let _ = b as *mut u32; let _ = a.cast::<u16>(); let _ = b.cast::<u64>(); let _ = b.cast::<u8>(); let _ = b.cast_const(); let _ = b as usize; }";
    let source = SourceFile::parse(text, Edition::Edition2024);
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    let written = sites
        .iter()
        .map(|site| text.get(std::ops::Range::<usize>::from(site.range)))
        .collect::<Vec<_>>();
    assert_eq!(
        written,
        [
            Some("a as *const u32"),
            Some("b as *mut u32"),
            Some("a.cast::<u16>()"),
            Some("b.cast::<u64>()"),
            Some("b.cast::<u8>()"),
        ]
    );
    assert!(
        sites
            .iter()
            .all(|site| site.ask().want == Want::PointerAlignment)
    );
}
