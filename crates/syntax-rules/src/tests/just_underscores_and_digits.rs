use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_identifier_patterns_and_preserves_named_underscores() {
    let source = r#"
        struct Packet { _8: u8 }
        trait Extension { fn default(_9: u8) { let _10 = 0; } }
        const SAMPLE: () = { let _11 = 0; };
        fn demo(_5: u8, packet: Packet) {
            let __ = 0;
            let mut r#_99 @ _ = 0;
            let _2_amount = packet._8;
            let Packet { _8: value } = packet;
            let _ = value;
            let _ = |_12: u8| { let _13 = 0; };
        }
    "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let names: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
        .filter_map(|pattern| super::check(&pattern))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(names, ["_5", "__", "r#_99", "_13"]);
}
