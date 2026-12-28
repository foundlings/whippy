use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_only_the_outer_type_of_written_let_statements() {
    let source = r#"
        fn demo() {
            let _ : _ = 2;
            let late: _;
            late = 0;
            let ((item,)): _ = (2,);
            let array: [_; 1] = [3];
            let nested: Vec<_> = vec![4];
        }
    "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter_map(|statement| super::check(&statement))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        sites,
        ["let _ : _ = 2;", "let late: _;", "let ((item,)): _ = (2,);"]
    );
}
