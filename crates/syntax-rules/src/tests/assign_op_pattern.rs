use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Reason};

fn count(source: &str) -> usize {
    let nodes = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants();
    nodes.filter_map(|node| check(&node)).count()
}

#[test]
fn requires_the_assignment_shape() {
    assert_eq!(count("fn f(mut x: i32) { x = 3 + x; }"), 1);
    assert_eq!(count("fn f(mut x: i32) { x = x * 2 + x; x = 2 - x; }"), 0);
}

#[test]
fn known_array_and_reference_operands_have_primitive_evidence() {
    assert_eq!(count("fn f(a: &mut [i32; 3]) { a[0] = a[0] + a[1]; }"), 1);
    assert_eq!(count("fn f(a: &mut i32) { *a = *a + 1; }"), 1);
    assert_eq!(count("fn f(a: &mut [Other; 3]) { a[0] = a[0] + a[1]; }"), 0);
}

#[test]
fn unresolved_typed_operator_evidence_never_becomes_a_finding() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "use std::ops::Add; fn f<T: Add<T, Output = T>>(mut value: T, rhs: T) { value = value + rhs; }",
        Edition::Edition2024,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::TypedSite::lower(&node));
    let site = site.ok_or("expected generic assignment site")?;
    let facts: Facts = [Fact {
        ask: site.question(),
        answer: Answer::Unavailable(Reason::UnknownType),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    if site.check(&facts).is_some() {
        return Err("unavailable operator evidence reported a finding");
    }
    Ok(())
}

#[test]
fn indexed_addition_requires_distinct_literal_indices_on_one_base() {
    for (expr, expected) in [
        ("v[0] = v[0] + v[1]", Some("v[0] += v[1]")),
        ("v[1] = v[0] + v[2]", None),
        ("v[1] = v[1] + v[1usize]", None),
        ("v[1] = v[1] + w[2]", None),
        ("v[i] = v[i] + v[2]", None),
        ("v[1] = v[1] + v[2 + 3]", None),
    ] {
        let parsed = SourceFile::parse(
            &format!("fn f(mut v: Vec<i32>) {{ {expr}; }}"),
            Edition::Edition2024,
        );
        let replacement = parsed
            .tree()
            .syntax()
            .descendants()
            .find_map(|node| super::TypedSite::lower(&node))
            .and_then(|site| site.replacement);
        assert_eq!(replacement.as_deref(), expected, "{expr}");
    }
}
