use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_only_cooked_nul_terminated_string_pointers() {
    let parsed = SourceFile::parse(
        "fn f() { let _ = b\"x\\0\".as_ptr(); let _ = b\"x\".as_ptr(); let _ = b\"x\\\\0\".as_ptr(); let _ = br#\"x\\0\"#.as_ptr(); }",
        Edition::CURRENT,
    );
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node, true))
            .count(),
        1,
    );
}
