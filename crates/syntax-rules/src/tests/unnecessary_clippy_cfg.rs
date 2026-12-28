use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn requires_clippy_cfg_and_a_clippy_lint() {
    let source = "#[cfg_attr(clippy, deny(clippy::non_minimal_cfg))] fn a() {}\n#[cfg_attr(clippy, deny(dead_code))] fn b() {}\n#[cfg_attr(unix, deny(clippy::non_minimal_cfg))] fn c() {}";
    let count = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Attr::cast)
        .filter_map(|attr| super::check(&attr))
        .count();
    assert_eq!(count, 1);
}
