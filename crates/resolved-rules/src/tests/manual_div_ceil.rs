use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(x: u32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .any(|binary| Site::lower(&binary).is_some())
}

fn reports_signed(source: &str) -> bool {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let Some(site) = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .find_map(|binary| Site::lower(&binary))
    else {
        return false;
    };
    let facts = site
        .asks()
        .into_iter()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Type(Type::Integer("i32".to_owned())),
        })
        .collect::<Facts>();
    site.check(&facts).is_some()
}

#[test]
fn matches_one_less_than_the_divisor() {
    assert!(lowers("(x + (8 - 1)) / 8"));
    assert!(lowers("(x + 7) / 8"));
    assert!(lowers("(7 + x) / 8"));
    assert!(lowers("(x + 8 - 1) / 8"));
    assert!(!lowers("(x + (7 - 1)) / 8"));
    assert!(!lowers("(x + 6) / 8"));
}

#[test]
fn signed_division_requires_the_integer_roundings_feature() {
    assert!(!reports_signed("fn f(x: i32) { let _ = (x + 7) / 8; }"));
    assert!(reports_signed(
        "#![feature(int_roundings)] fn f(x: i32) { let _ = (x + 7) / 8; }"
    ));
}
