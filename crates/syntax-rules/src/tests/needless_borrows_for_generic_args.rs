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

fn demand(calls: &str) -> (usize, usize) {
    let text = format!(
        r#"
        use std::process::Command;
        fn accept<T: Copy>(_: T) {{}}
        fn run(mut value: i32) {{ {calls} }}
    "#
    );
    let source = SourceFile::parse(&text, Edition::CURRENT);
    assert!(source.errors().is_empty());
    super::LOOKUPS.set(0);
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .count();
    (super::LOOKUPS.get(), sites)
}

#[test]
fn lookup_requires_a_candidate_argument() {
    let calls = r#"accept(value); accept(&mut value); accept(&42);
        Command::new("git").args(["status"]); Command::new("git").arg("status");"#;
    assert_eq!(demand(&calls.repeat(20)), (0, 0));
    assert_eq!(demand("accept(&value);"), (1, 1));
    assert_eq!(demand(r#"Command::new("git").args(&["status"]);"#), (1, 1));
}
