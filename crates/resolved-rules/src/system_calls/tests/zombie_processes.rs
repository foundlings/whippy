#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn finds_unwaited_child_and_ignores_waited_child() {
    let source = r#"fn f() { let _child = std::process::Command::new("x").spawn().unwrap(); let mut child = std::process::Command::new("x").spawn().unwrap(); child.wait(); }"#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::zombie_processes::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}

#[test]
fn finds_discarded_direct_calls_but_not_consumed_calls() {
    let source = r#"
        use std::process::Child;
        fn child() -> Child { loop {} }
        fn f() {
            child();
            let _ = child();
            let _ = child().wait();
            let _ = child().wait_with_output();
        }
    "#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::zombie_processes::lower(&node))
        .collect();
    assert_eq!(sites.len(), 2);
}

#[test]
fn finds_incomplete_waits_on_simple_paths() {
    let source = r#"
        fn early(flag: bool) {
            let mut child = std::process::Command::new("x").spawn().unwrap();
            if flag { return; }
            child.wait().unwrap();
        }
        fn no_else(flag: bool) {
            let mut child = std::process::Command::new("x").spawn().unwrap();
            if flag { child.wait().unwrap(); }
        }
        fn then_only(flag: bool) {
            let mut child = std::process::Command::new("x").spawn().unwrap();
            if flag { child.wait().unwrap(); } else { }
        }
        fn else_only(flag: bool) {
            let mut child = std::process::Command::new("x").spawn().unwrap();
            if flag { } else { child.wait().unwrap(); }
        }
    "#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::zombie_processes::lower(&node))
        .collect();
    assert_eq!(sites.len(), 4);
}

#[test]
fn ignores_complete_or_uncertain_wait_uses() {
    let source = r#"
        fn both(flag: bool) {
            let mut child = std::process::Command::new("x").spawn().unwrap();
            if flag { child.wait().unwrap(); } else { child.wait().unwrap(); }
        }
        fn later_wait(flag: bool) {
            let mut child = std::process::Command::new("x").spawn().unwrap();
            if flag { child.kill().unwrap(); }
            child.wait().unwrap();
        }
        fn transferred() {
            let child = std::process::Command::new("x").spawn().unwrap();
            consume(child);
        }
        fn wait_or_transfer(flag: bool) {
            let mut child = std::process::Command::new("x").spawn().unwrap();
            if flag { child.wait().unwrap(); } else { consume(child); }
        }
        fn returning_wait() -> std::io::Result<std::process::ExitStatus> {
            let mut child = std::process::Command::new("x").spawn().unwrap();
            return child.wait();
        }
        fn custom_method() {
            let mut child = std::process::Command::new("x").spawn().unwrap();
            child.custom_wait();
        }
        trait ChildExtension { fn custom_wait(&mut self); }
        impl ChildExtension for std::process::Child { fn custom_wait(&mut self) {} }
        fn consume(_: std::process::Child) {}
    "#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::super::zombie_processes::lower(&node))
        .collect();
    // Both discarded consume calls need a result type check. No spawn should remain.
    assert_eq!(sites.len(), 2);
    for site in sites {
        assert_eq!(
            site.candidate.range.len(),
            ra_ap_syntax::TextSize::of("consume(child)")
        );
    }
}

#[test]
fn returning_or_transferring_a_spawn_is_not_discarding_it() {
    let source = r#"
        fn spawn() -> std::process::Child {
            return std::process::Command::new("x").spawn().unwrap();
        }
        fn pass() {
            take(std::process::Command::new("x").spawn().unwrap());
        }
    "#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    for node in tree.syntax().descendants() {
        if let Some(site) = super::super::zombie_processes::lower(&node) {
            assert!(site.asks.definition.is_none());
        }
    }
}
