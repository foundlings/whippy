use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn finds_only_an_earlier_plain_name_in_the_same_parameter_list() {
    let source = r#"
        fn outer(mut value: u8, _value: u8) {
            fn nested(_value: u8, value: u8, __value: u8) {}
            let _ = |r#item: u8, _item: u8| {};
        }
        type Pointer = fn(item: u8, _item: u8);
        fn conditional(item: u8, #[cfg(any())] _item: u8) {}
        fn destructured((entry, _entry): (u8, u8)) {}
        trait Extension { fn declaration(original: i32, _original: i32); }
    "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut candidates = Vec::new();
    for parameters in tree.syntax().descendants().filter_map(ast::ParamList::cast) {
        super::check(&parameters, &mut candidates);
    }
    let sites: Vec<_> = candidates
        .iter()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(sites, ["mut value", "r#item", "original"]);
}
