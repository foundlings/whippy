#![allow(clippy::indexing_slicing)]
use ra_ap_syntax::{AstNode, SourceFile};

#[test]
fn threshold_selects_first_excess_block() {
    let source = SourceFile::parse(
        "fn f() { if true { if true { let _ = 1; } } }",
        ra_ap_syntax::Edition::CURRENT,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| crate::excessive_nesting::Site::lower(&node))
        .collect::<Vec<_>>();
    assert!(sites.iter().any(|site| site.check(2).is_some()));
}
