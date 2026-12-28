use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_primitive_radix_ten_calls_outside_constants() {
    let tree = SourceFile::parse(
        "fn f(s: &str) { let _ = u32::from_str_radix(s, 10); let _ = i64::from_str_radix(s, 16); let _ = String::from_str_radix(s, 10); } const _: Option<u32> = u32::from_str_radix(\"1\", 10).ok();",
        Edition::Edition2024,
    )
    .tree();
    let reports: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(reports.len(), 1);
}
