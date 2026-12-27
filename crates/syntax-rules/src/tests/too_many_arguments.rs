use ra_ap_syntax::{AstNode, SourceFile, Edition, ast};
use super::Signature;
#[test]
fn count_self_and_active_params_but_skip_foreign_abis_and_trait_impls() {
    let parsed = SourceFile::parse(
        r#"
        trait T {fn call(&self,b:u8);}
        impl T for u8 {fn call(&self,b:u8){}}
        pub extern "C" fn external(a:u8,b:u8){}
        fn two(a:u8,#[cfg(any())] b:u8){}
    "#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let file = parsed.tree();
    let excluded = file
        .syntax()
        .descendants()
        .filter_map(ast::Param::cast)
        .filter(|p| p.syntax().text().to_string().contains("cfg"))
        .map(|p| p.syntax().text_range())
        .collect::<Vec<_>>();
    let count = |threshold, disabled: &[_]| {
        file.syntax()
            .descendants()
            .filter_map(|node| Signature::lower(&node))
            .filter_map(|s| s.check(threshold, disabled))
            .count()
    };
    assert_eq!(count(1, &[]), 2);
    assert_eq!(count(1, &excluded), 1);
    assert_eq!(count(2, &[]), 0);
}
