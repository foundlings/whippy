use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_literals_under_written_operand_wrappers() {
    let parsed = SourceFile::parse(
        r#"fn check() {
        let _ = 29 & { 1; -53 };
        current ^= (99);
        current &= const { 29 };
        let _ = current ^ 0x53;
        let _ = current & 63;
        let _ = current & 64;
        let _ = current << 29;
        let _ = current & 340282366920938463463374607431768211455u128;
        let _ = current & (45 + 5);
    }"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(spans, ["29", "53", "99"]);
}
