use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn selects_only_leading_where_clauses_on_associated_definitions() {
    let parsed = SourceFile::parse(
        "trait Values {\n\
            type Item<'a> where Self: 'a;\n\
            type Plain;\n\
        }\n\
        impl Values for () {\n\
            type Item<'a> /* target */ where Self: 'a = &'a ();\n\
            type Plain = ();\n\
            type Tail<'a> = &'a () where Self: 'a;\n\
        }\n\
        type Alias<T> where T: Copy = T;",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::TypeAlias::cast)
        .filter_map(|item| super::check(item.syntax()))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(spans, ["where"]);
}
