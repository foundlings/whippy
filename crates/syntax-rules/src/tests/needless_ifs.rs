use ra_ap_syntax::{Edition, SourceFile};
#[test]
fn reports_empty_side_effect_free_if_only() {
    let tree = SourceFile::parse("fn f(flag: bool) { if flag {} if call() {} if flag { work(); } if flag {} else {} }", Edition::Edition2024).tree();
    let found = tree.syntax().descendants().filter_map(|node| super::check(&node)).count();
    assert_eq!(found, 1);
}
