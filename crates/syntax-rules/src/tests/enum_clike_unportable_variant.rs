use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_only_explicit_pointer_discriminants_outside_the_32_bit_range() {
    let tree = SourceFile::parse(
        "#[repr(usize)] enum U { A = 0x1_0000_0000, B = 0xffff_ffff } #[repr(isize)] enum I { A = -2_147_483_649, B = 2_147_483_647 } #[repr(u64)] enum F { A = 0x1_0000_0000 }",
        Edition::Edition2024,
    )
    .tree();
    let reports: Vec<_> = tree
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .collect();
    assert_eq!(reports.len(), 2);
}
