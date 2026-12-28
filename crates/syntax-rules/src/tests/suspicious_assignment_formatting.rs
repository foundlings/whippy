use super::check;
use crate::operator_spacing::AdjacentOperators;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn joint_assignment_operators() {
    let source = "fn f() { n =-7; n =* &x; ok =! done; n = -7; n +=- 3; let n =- 4; }";
    let count = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| AdjacentOperators::lower(&node))
        .filter_map(|site| check(&site))
        .count();
    assert_eq!(count, 3);
}
