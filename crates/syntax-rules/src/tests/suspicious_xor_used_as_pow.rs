use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn suggests_power_for_decimal_right_operands() {
    let parsed = SourceFile::parse(
        "fn check() { let _ = 3 ^ 4; let _ = 0x10 ^ (3); let _ = (1_000) ^ 2; let _ = 5 ^ 0x10; let _ = x ^ 2; let _ = 2 ^ x; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let findings = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|(_, replacement)| replacement)
        .collect::<Vec<_>>();
    assert_eq!(findings, ["3.pow(4)", "16.pow(3)", "1000.pow(2)"]);
}

#[test]
fn retains_integer_suffixes() {
    let parsed = SourceFile::parse("fn check() { let _ = 2u32 ^ 5u32; }", Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let finding = tree
        .syntax()
        .descendants()
        .find_map(|node| super::check(&node));
    assert_eq!(
        finding
            .as_ref()
            .map(|(_, replacement)| replacement.as_str()),
        Some("2u32.pow(5u32)")
    );
}
