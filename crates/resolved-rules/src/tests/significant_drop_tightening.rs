use ra_ap_syntax::{AstNode as _, Edition, SourceFile};

#[test]
fn lowers_supported_and_rejects_terminal_and_explicit_drop() {
    let parsed = SourceFile::parse(
        "use std::sync::Mutex; fn f(m: &Mutex<i32>) { let g = m.lock().unwrap(); let a = g.abs(); work(a); } fn end(m: &Mutex<i32>) { let g = m.lock().unwrap(); let _ = g.abs(); } fn explicit(m: &Mutex<i32>) { let g = m.lock().unwrap(); let a = g.abs(); drop(g); work(a); }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .count();
    assert_eq!(sites, 1);
}

#[test]
fn recognizes_repeated_direct_uses_before_trailing_work() {
    let parsed = SourceFile::parse(
        "use std::sync::Mutex; fn f(m: &Mutex<i32>) { let g = m.lock().unwrap(); let a = g.abs(); let b = g.is_positive(); work((a, b)); }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .count();
    assert_eq!(sites, 1);
}

#[test]
fn rejects_shadowing_and_later_guard_access() {
    for body in [
        "let n = g.abs(); let g = g.abs(); work(n);",
        "let n = g.abs(); work(n); let _ = *g;",
        "let n = g.abs(); work(n); if check() { consume(g); }",
        "let n = g.abs(); work(n); drop ( g );",
    ] {
        let source = format!("fn f(m: &Mutex<i32>) {{ let g = m.lock().unwrap(); {body} }}");
        let tree = SourceFile::parse(&source, Edition::Edition2021).tree();
        assert!(
            tree.syntax()
                .descendants()
                .all(|node| super::Site::lower(&node).is_none()),
            "{body}"
        );
    }
}
