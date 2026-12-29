use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_braced_vec_and_accepts_bracketed_vec() {
    let parsed = SourceFile::parse(
        "fn f() { let _ = vec!{1}; let _ = vec![2]; }",
        Edition::CURRENT,
    );
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        1
    );
}
