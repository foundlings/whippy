use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn lowers_direct_strlen_as_ptr_calls() {
    let parsed = SourceFile::parse(
        "fn f() { let _ = libc::strlen(value.as_ptr()); let _ = other::length(value.as_ptr()); }",
        Edition::CURRENT,
    );
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::Site::lower(&node))
            .count(),
        1,
    );
}
