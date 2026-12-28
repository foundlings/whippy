use super::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_only_supported_shapes() {
    for (expression, count) in [
        ("!!a", 1_usize),
        ("!(!a && b)", 1),
        ("a && true", 1),
        ("!(x == y)", 1),
        ("!a == b", 1),
        ("!a && !b", 0),
        ("a && b && a", 1),
        ("a && false", 0),
        ("!(a && b)", 0),
        ("!!next()", 0),
    ] {
        let source = format!("fn f() {{ let _ = {expression}; }}");
        let observed = SourceFile::parse(&source, Edition::Edition2024)
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| lower(&node))
            .count();
        assert_eq!(observed, count, "{expression}");
    }
}
