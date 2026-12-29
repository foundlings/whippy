use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn checks_primitive_min_max_method_casts_and_ignores_custom_names() {
    let tree = SourceFile::parse("struct T; impl T { fn max() {} } fn f() { let _ = u16::max as usize; let _ = T::max as usize; let _ = 1u16 as usize; }", Edition::CURRENT).tree();
    assert_eq!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .count(),
        1
    );
}
