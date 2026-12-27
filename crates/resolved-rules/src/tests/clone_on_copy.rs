use crate::Cloning;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn a_copy_that_is_borrowed_or_mutated_is_not_a_redundant_clone() {
    let found = SourceFile::parse(
        "fn f() { a.clone(); g(b.clone()); &c.clone(); &mut (d.clone()); let ref e = x.clone();
                  h.clone().touch(); touch(i).with(j.clone()); }",
        Edition::Edition2024,
    )
    .tree()
    .syntax()
    .descendants()
    .filter_map(|node| Cloning::lower(&node).map(|_| node.text().to_string()))
    .collect::<Vec<_>>();
    assert_eq!(found, ["a.clone()", "b.clone()", "j.clone()"]);
}
