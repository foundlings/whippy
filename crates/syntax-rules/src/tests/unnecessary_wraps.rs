use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn requires_the_success_wrapper_on_each_tail() {
    let file = SourceFile::parse(
        "fn both(ok: bool) -> Option<u8> { if ok { Some(9) } else { Some(8) } } fn mixed(ok: bool) -> Option<u8> { if ok { Some(9) } else { None } } fn nested() -> Option<u8> { Some(return None) } pub fn exposed() -> Result<u8, ()> { Ok(9) }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let findings: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(|function| super::check(&function, |_| false))
        .collect();
    assert_eq!(findings.len(), 1);
}
