use super::check;
use crate::operator_spacing::AdjacentOperators;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn only_joined_operators_with_detached_operand() {
    let source =
        "fn f() { let _ = n>- 7; let _ = ready&&! /* gap */ done; let _ = n>-7; let _ = n > - 7; }";
    let count = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| AdjacentOperators::lower(&node))
        .filter_map(|site| check(&site))
        .count();
    assert_eq!(count, 2);
}
