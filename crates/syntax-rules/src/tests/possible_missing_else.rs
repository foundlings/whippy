use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn only_consecutive_if_and_block_expressions() {
    let source = "fn f() { if a {} if b {}; if a {} /* comment */ if b {} if c {} unsafe {} if a {}\nif b {} }";
    let mut findings = Vec::new();
    for node in SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
    {
        check(&node, source, &mut findings);
    }
    assert_eq!(findings.len(), 3);
}
