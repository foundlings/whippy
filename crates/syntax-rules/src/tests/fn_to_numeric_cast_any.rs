use crate::function_cast::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn includes_usize_and_explicit_closure_to_function_pointer_casts() {
    let source = SourceFile::parse(
        "fn target() {} fn direct() { let _ = target as usize; let closure = || {}; let _ = (closure as fn()) as usize; let _ = target as fn(); }",
        Edition::CURRENT,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(sites.iter().all(|site| {
        site.lints()
            .any(|lint| lint.name == "clippy::fn_to_numeric_cast_any")
    }));
}
