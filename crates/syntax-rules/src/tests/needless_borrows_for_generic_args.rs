use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_borrowed_copy_argument_for_copy_generic() {
    let source = SourceFile::parse(
        "fn accept<T: Copy>(_: T) {} fn needs_reference<T: Copy>(_: &T) {} fn f(value: i32) { accept(&value); needs_reference(&value); }",
        Edition::CURRENT,
    );
    let candidates = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
    let command = SourceFile::parse(
        "use std::process::Command; fn f() { let _ = Command::new(\"ls\").args(&[\"-a\"]); }",
        Edition::CURRENT,
    );
    let candidates = command
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
}
