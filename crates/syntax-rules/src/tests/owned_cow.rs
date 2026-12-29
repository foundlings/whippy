use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_standard_cow_with_owned_string() {
    let source = SourceFile::parse(
        "use std::borrow::Cow; fn f(_: Cow<'static, String>) {}",
        Edition::CURRENT,
    );
    let candidates = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
}
