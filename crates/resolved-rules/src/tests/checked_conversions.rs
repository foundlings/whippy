use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Fact, Provenance};

fn reports(source: &str, parameter_type: &str) -> usize {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    tree.syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .filter(|site| {
            let facts: Facts = site
                .asks()
                .into_iter()
                .map(|ask| {
                    let answer = if matches!(
                        ask.want,
                        Want::Parameter | Want::IntegerBoundary | Want::SameLocal(_)
                    ) {
                        Answer::Holds(true)
                    } else {
                        Answer::Type(Type::Integer(parameter_type.to_owned()))
                    };
                    Fact {
                        ask,
                        provenance: Provenance::Source,
                        answer,
                    }
                })
                .collect();
            site.check(&facts).is_some()
        })
        .count()
}

#[test]
fn recognizes_unsigned_parameter_maximum_forms_and_conjunctions() {
    assert_eq!(
        reports(
            "fn f(value: u32) {
                value <= i32::MAX as u32;
                value <= i32::max_value() as u32;
                value <= u16::MAX as u32 && value as i32 == 5;
                value <= u16::max_value() as u32 && value as i32 == 5;
             }",
            "u32",
        ),
        4
    );
}

#[test]
fn requires_a_unsigned_parameter_and_matching_bound_type() {
    assert_eq!(
        reports("fn f(value: i64) { value <= i32::MAX as i64; }", "i64"),
        0
    );
    assert_eq!(
        reports("fn f(value: u32, bound: u32) { value <= bound; }", "u32"),
        0
    );
    assert_eq!(
        reports("fn f(value: u32) { value < i32::MAX as u32; }", "u32"),
        0
    );
}

#[test]
fn closure_shadowing_uses_the_resolved_parameter_type() {
    assert_eq!(
        reports(
            "fn f(value: u32) { let _ = (|value: i32| value <= i16::MAX as i32)(0); }",
            "i32",
        ),
        0
    );
}

#[test]
fn excludes_constant_contexts() {
    assert_eq!(
        reports(
            "const fn f(value: u32) { value <= i32::MAX as u32; }
             const VALUE: bool = 1u32 <= i32::MAX as u32;",
            "u32",
        ),
        0
    );
}
