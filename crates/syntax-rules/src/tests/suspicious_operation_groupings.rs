use super::{lower, repeated_receiver};
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn findings(source: &str) -> Vec<ra_ap_syntax::TextRange> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .map(|candidate| candidate.range)
        .collect()
}

fn repeated_findings(source: &str) -> Vec<(ra_ap_syntax::TextRange, String)> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| repeated_receiver(&node))
        .map(|(candidate, replacement)| (candidate.range, replacement))
        .collect()
}

#[test]
fn warns_only_for_a_unique_crossed_field_pair() {
    let source = r#"
        struct S { a: i32, b: i32, c: i32 }
        fn crossed(s1: &S, s2: &S) -> bool {
            s1.a < s2.a && s1.a < s2.b && s1.c < s2.c
        }
    "#;
    let actual = findings(source);
    assert!(source.contains("s1.a < s2.b"));
    let expected = source.split("s1.a < s2.b").next().map_or(0, str::len);
    assert_eq!(actual.len(), 1);
    assert_eq!(
        actual.first().map(|range| usize::from(range.start())),
        Some(expected)
    );
}

#[test]
fn warns_for_crossed_products_and_keeps_aligned_products_clean() {
    let source = r#"
        struct S { a: i32, b: i32, c: i32 }
        fn aligned(s1: &S, s2: &S) -> i32 {
            s1.a * s2.a + s1.b * s2.b + s1.c * s2.c
        }
        fn crossed(s1: &S, s2: &S) -> i32 {
            s1.a * s2.a + s1.b * s2.c + s1.c * s2.c
        }
    "#;
    let actual = findings(source);
    assert!(source.contains("s1.b * s2.c"));
    let expected = source.split("s1.b * s2.c").next().map_or(0, str::len);
    assert_eq!(actual.len(), 1);
    assert_eq!(
        actual.first().map(|range| usize::from(range.start())),
        Some(expected)
    );
}

#[test]
fn suppresses_ambiguous_or_unsupported_shapes() {
    let source = r#"
        fn f(a: i32, b: i32, c: i32, d: i32, flag: bool) {
            let _ = a == b && c == d;
            let _ = a == b && a == c;
            let _ = (a == b) && (a == c) && (a == d);
            let _ = a * b + c * d;
            if flag && a == b { }
        }
    "#;
    assert!(findings(source).is_empty());
}

#[test]
fn reports_one_candidate_for_parenthesized_chain() {
    let source = r#"
        struct S { a: i32, b: i32, c: i32 }
        fn crossed(s1: &S, s2: &S) -> bool {
            ((s1.a == s2.a) && (s1.b == s2.c) && (s1.c == s2.c))
        }
    "#;
    assert_eq!(findings(source).len(), 1);
}
#[test]
fn only_written_subchains_can_establish_a_unique_outlier() {
    let source = r#"
        fn products(s1: S, s2: S) {
            let _ = s1.a * s2.a + s1.b * s2.c + s1.c * s2.d;
            let _ = s1.b * s2.c + s1.c * s2.d + s1.a * s2.a;
            let _ = s1.a * s2.a + (s1.b * s2.c + s1.c * s2.d);
            let _ = s1.a * s2.a + (s1.d * s2.b + s1.c * s2.c);
        }
    "#;
    let actual = findings(source);
    assert_eq!(actual.len(), 2);
    let starts: Vec<_> = actual
        .iter()
        .map(|range| usize::from(range.start()))
        .collect();
    let expected: Vec<_> = [source.find("s1.b * s2.c"), source.find("s1.d * s2.b")]
        .into_iter()
        .flatten()
        .collect();
    assert_eq!(starts, expected);
}

#[test]
fn complete_prefix_ends_at_a_parenthesized_product() {
    for expression in [
        "((p.x * q.x) + (p.y * q.y)) + ((p.z * q.y) + (p.w * q.w))",
        "(p.x * q.x) + ((p.y * q.y) + (p.z * q.y) + (p.w * q.w))",
    ] {
        let text = format!("fn f(p: P, q: P) {{ let _ = {expression}; }}");
        let actual = findings(&text);
        assert_eq!(actual.len(), 1, "{expression}");
        assert_eq!(
            actual.first().map(|range| usize::from(range.start())),
            text.find("p.z * q.y")
        );
    }
}

#[test]
fn repairs_repeated_receivers_at_each_term_position() {
    let source = r#"
        fn f(a: P, b: P) {
            let _ = a.x * b.x + b.y * b.y + a.z * b.z;
            let _ = a.x * b.x + a.y * a.y + a.z * b.z;
            let _ = a.x * a.x + a.y * b.y + a.z * b.z;
        }
    "#;
    let actual = repeated_findings(source);
    let expected = [
        ("b.y * b.y", "a.y * b.y"),
        ("a.y * a.y", "a.y * b.y"),
        ("a.x * a.x", "a.x * b.x"),
    ];
    assert_eq!(actual.len(), expected.len());
    for ((range, replacement), (needle, expected_replacement)) in actual.iter().zip(expected) {
        let span = usize::from(range.start())..usize::from(range.end());
        assert_eq!(source.get(span), Some(needle));
        assert_eq!(replacement, expected_replacement);
    }
}

#[test]
fn handles_two_terms_parentheses_division_and_call_arguments() {
    let source = r#"
        fn f(a: P, b: P) {
            let _ = (a.x * b.x + b.y * b.y) / 2;
            consume(a.x * b.x + a.y * a.y);
        }
    "#;
    let actual = repeated_findings(source);
    assert_eq!(actual.len(), 2);
    assert_eq!(actual[0].1, "a.y * b.y");
    assert_eq!(actual[1].1, "a.y * b.y");
}

#[test]
fn rejects_consistent_squares_and_ambiguous_or_nested_products() {
    let source = r#"
        fn f(a: P, b: P, c: P) {
            let _ = a.x * a.x + a.y * a.y;
            let _ = a.x * b.x + c.y * c.y;
            let _ = a.x * b.x + a.y * a.y + b.z * b.z;
            let _ = a.inner.x * b.inner.x + a.inner.y * a.inner.y;
            let _ = -a.x * a.x + a.y * b.y;
        }
    "#;
    assert!(repeated_findings(source).is_empty());
}
