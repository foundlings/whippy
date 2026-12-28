use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_wildcards_beside_bindings_and_leaves_rest_patterns_alone() {
    let source = r#"
        fn demo() {
            let ref mut item @ _ = 0;
            let around @ (_) = 0;
            match [1, 2, 3] { [first @ _, rest @ ..] => (), _ => () }
            match Some(3) { payload @ Some(_) => (), _ => () }
        }
    "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
        .filter_map(|binding| super::check(&binding))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(sites, ["ref mut item @ _", "first @ _"]);
}
