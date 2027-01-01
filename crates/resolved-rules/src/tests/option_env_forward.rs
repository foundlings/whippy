use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::Want;

fn sites(source: &str) -> Vec<crate::extraction::Site> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    tree.syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .filter_map(|call| super::lower(&call))
        .collect()
}

#[test]
fn lowers_a_single_forwardable_expression_shape() {
    let source = r#"macro_rules! wrap { ($expr:expr) => { $expr }; } fn f() { wrap!(  option_env!("VALUE").unwrap()  ); }"#;
    let lowered = sites(source);
    assert_eq!(lowered.len(), 1);
    assert_eq!(
        lowered.first().map(|site| site.question().want),
        Some(Want::BuiltinOptionEnv),
    );
    assert!(lowered.first().is_some_and(|site| {
        source.get(usize::from(site.range.start())..usize::from(site.range.end()))
            == Some(r#"option_env!("VALUE").unwrap()"#)
    }));

    for source in [
        r#"macro_rules! wrap { ($expr:expr) => { $expr }; } fn f() { wrap!(option_env!("VALUE").expect("missing")); }"#,
        r#"macro_rules! discard { ($expr:expr) => { "ignored" }; } fn f() { discard!(option_env!("VALUE").unwrap()); }"#,
    ] {
        assert_eq!(sites(source).len(), 1);
    }
    for source in [
        r#"macro_rules! wrap { ($expr:expr) => { $expr }; } fn f() { wrap!(option_env!("VALUE").unwrap_or("")); }"#,
        r#"macro_rules! wrap { ($expr:expr) => { $expr }; } fn f() { wrap!(Some("VALUE").unwrap()); }"#,
        r#"macro_rules! wrap { ($expr:expr) => { $expr }; } fn f() { wrap!(identity!(option_env!("VALUE").unwrap())); }"#,
    ] {
        assert!(sites(source).is_empty());
    }
}
