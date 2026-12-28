use super::*;

fn lowers(branch: &str) -> bool {
    let source = format!("fn f() {{ {branch} }}");
    ra_ap_syntax::SourceFile::parse(&source, ra_ap_syntax::Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .any(|branch| Subtraction::lower(&branch).is_some())
}

#[test]
fn a_guard_must_match_the_subtraction_and_branch_effects() {
    assert!(lowers("if x > 0 { x = x - 1; }"));
    assert!(lowers("if x < y { 0 } else { x - y }"));
    assert!(lowers("if x * 2 >= y { x * 2 - y } else { 0 }"));
    assert!(!lowers("if x > y { y - x } else { 0 }"));
    assert!(!lowers("if x > y { log(); x - y } else { 0 }"));
    assert!(!lowers("if read() > y { read() - y } else { 0 }"));
}
