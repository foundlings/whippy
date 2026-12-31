use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type, Want};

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

fn reports_with_divisor_type(source: &str, divisor_type: Type) -> bool {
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
        .map(|ask| {
            let answer = match ask.want {
                Want::SameLocal(_) => Answer::Holds(true),
                Want::Type if ask.span == crate::span(site.divisor) => {
                    Answer::Type(divisor_type.clone())
                },
                Want::Type => Answer::Type(Type::Integer("u64".to_owned())),
                _ => Answer::Holds(false),
            };
            Fact {
                ask,
                provenance: Provenance::Source,
                answer,
            }
        })
        .collect::<Facts>();
    site.check(&facts).is_some()
}

fn msrv_supports(source: &str, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .find_map(|binary| Site::lower(&binary))
        .is_some_and(|site| site.supports_msrv(configured, manifest))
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
fn honors_effective_msrv_precedence() {
    let source = "fn f(x: u32) { let _ = (x + 3) / 4; }";
    assert!(!msrv_supports(source, None, Some((1, 72))));
    assert!(msrv_supports(source, None, Some((1, 73))));
    assert!(!msrv_supports(source, Some("1.72"), Some((1, 73))));
    assert!(msrv_supports(source, Some("1.73"), Some((1, 72))));
    assert!(!msrv_supports(
        "#[clippy::msrv = \"1.72\"] fn f(x: u32) { let _ = (x + 3) / 4; }",
        Some("1.73"),
        Some((1, 73)),
    ));
    assert!(msrv_supports(
        "#[clippy::msrv = \"1.73\"] fn f(x: u32) { let _ = (x + 3) / 4; }",
        Some("1.72"),
        Some((1, 72)),
    ));
}

#[test]
fn signed_division_requires_the_integer_roundings_feature() {
    assert!(!reports_signed("fn f(x: i32) { let _ = (x + 7) / 8; }"));
    assert!(reports_signed(
        "#![feature(int_roundings)] fn f(x: i32) { let _ = (x + 7) / 8; }"
    ));
}

#[test]
fn accepts_one_shared_unsigned_divisor_reference() {
    let source = "fn f(value: u64, divisor: &u64) { let _ = (value + divisor - 1) / divisor; }";
    assert!(reports_with_divisor_type(
        source,
        Type::Reference(Box::new(Type::Integer("u64".to_owned()))),
    ));
}

#[test]
fn rejects_unsupported_divisor_references() {
    let source = "fn f(value: u64, divisor: &u64) { let _ = (value + divisor - 1) / divisor; }";
    assert!(!reports_with_divisor_type(
        source,
        Type::Reference(Box::new(Type::Other)),
    ));
    assert!(!reports_with_divisor_type(
        source,
        Type::Reference(Box::new(Type::Reference(Box::new(Type::Integer(
            "u64".to_owned(),
        ))))),
    ));
    assert!(!reports_with_divisor_type(
        "fn f(value: u64, divisor: &mut u64) { let _ = (value + divisor - 1) / divisor; }",
        Type::Reference(Box::new(Type::Integer("u64".to_owned()))),
    ));
    assert!(!reports_with_divisor_type(
        "fn f(value: i32, divisor: &i32) { let _ = (value + divisor - 1) / divisor; }",
        Type::Reference(Box::new(Type::Integer("i32".to_owned()))),
    ));
}
