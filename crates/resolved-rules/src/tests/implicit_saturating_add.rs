use super::*;

fn lowers(branch: &str) -> bool {
    let source = format!("fn f() {{ {branch} }}");
    ra_ap_syntax::SourceFile::parse(&source, ra_ap_syntax::Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .any(|branch| Increment::lower(&branch).is_some())
}

#[test]
fn requires_a_single_unit_increment_of_the_guarded_value() {
    assert!(lowers("if u8::MAX > x { x += 1; }"));
    assert!(!lowers("if u8::MAX < x { x += 1; }"));
    assert!(!lowers("if u8::MAX > x { y += 1; }"));
    assert!(!lowers("if u8::MAX > x { x += 1u8; }"));
    assert!(!lowers("if u8::MAX > x { x += 1; } else {}"));
}
