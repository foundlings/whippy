use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_character_and_byte_expressions_and_patterns() {
    let source = SourceFile::parse(
        "fn f(c: u8) { let _ = ('a')..('z'); let _ = 'b'..'z'; let _ = '0'..='9';
         match c { b'A'..b'Z' => (), 48..57 => (), _ => () } }",
        Edition::Edition2024,
    );
    let file = source.tree();
    let spans: Vec<_> = file
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|site| file.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(spans, ["('a')..('z')", "b'A'..b'Z'"]);
}
