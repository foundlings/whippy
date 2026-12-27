use super::Cloning;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn a_written_clone_is_lowered_unless_directly_borrowed() {
    let found = SourceFile::parse(
        "fn f() { a.clone(); g(b.clone()); &c.clone(); &mut (d.clone()); let ref e = x.clone();
                  h.clone().touch(); Clone::clone(&i); touch(i).with(j.clone()); }",
        Edition::Edition2024,
    )
    .tree()
    .syntax()
    .descendants()
    .filter_map(|node| Cloning::lower(&node).map(|_| node.text().to_string()))
    .collect::<Vec<_>>();
    assert_eq!(
        found,
        [
            "a.clone()",
            "b.clone()",
            "h.clone()",
            "Clone::clone(&i)",
            "j.clone()"
        ]
    );
}
