use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{StandardVariant, Want};

fn sites(source: &str) -> Vec<super::Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ast::IfExpr::can_cast(node.kind()))
        .filter_map(|node| super::lower(&node))
        .collect()
}

#[test]
fn lowers_tuple_and_arithmetic_if_let_cases() {
    let found = sites(
        r#"
        fn pair(value: Option<&str>) -> (bool, &str) {
            if let Some(inner) = value { (true, inner) } else { (false, "fallback") }
        }
        fn square(value: Option<u32>) -> u32 {
            if let Some(x) = value {
                let y = x * x;
                y * y
            } else {
                13
            }
        }
        "#,
    );
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|site| site.range.len() > 0));
}

#[test]
fn requires_standard_some_evidence() {
    let found = sites(
        "fn pair(value: Option<u8>) -> u8 { if let Some(inner) = value { inner } else { 0 } }",
    );
    assert!(found.iter().flat_map(|site| site.questions()).any(|ask| {
        ask.want == Want::StandardVariant(StandardVariant::OptionSome)
    }));
}

#[test]
fn rejects_else_if_const_complex_patterns_and_control_flow() {
    let found = sites(
        r#"
        fn chained(value: Option<u8>) -> u8 {
            if let Some(x) = value { x } else if let Some(y) = value { y } else { 0 }
        }
        const fn constant(value: Option<u8>) -> u8 {
            if let Some(x) = value { x } else { 0 }
        }
        fn complex(value: Option<(u8, u8)>) -> u8 {
            if let Some((0, y)) = value { y } else { 1 }
        }
        fn exits(value: Option<u8>) -> u8 {
            if let Some(x) = value { return x; } else { 0 }
        }
        "#,
    );
    assert!(found.is_empty());
}
