use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_empty_atomic_wait() {
    let parsed = SourceFile::parse(
        "fn f(flag: std::sync::atomic::AtomicBool) { while !flag.load(std::sync::atomic::Ordering::Relaxed) {} }",
        Edition::Edition2024,
    );
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 1);
}

#[test]
fn skips_non_atomic_custom_wait() {
    let parsed = SourceFile::parse(
        "struct Flag; impl Flag { fn load(&self) -> bool { false } } fn f(flag: Flag) { while !flag.load() {} }",
        Edition::Edition2024,
    );
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 0);
}
