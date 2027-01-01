use super::*;
use crate::operator_site::Site;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Fact, Provenance, Type};

fn reports(expr: &str) -> usize {
    let source = format!("fn f(x: u8) {{ let _ = {expr}; }}");
    let tree = SourceFile::parse(&source, Edition::Edition2024).tree();
    let mut sites = Vec::new();
    for node in tree.syntax().descendants() {
        Site::lower(&node, &mut sites, || true);
    }
    sites
        .iter()
        .flat_map(|site| {
            let facts: Facts = site
                .asks(|_, lint| lint.name == LINT.name)
                .into_iter()
                .map(|ask| Fact {
                    ask,
                    provenance: Provenance::Source,
                    answer: Answer::Type(Type::Integer(String::from("u8"))),
                })
                .collect();
            site.check(
                &facts,
                crate::manual_clamp::BoundOrder::Strict,
                true,
                None,
                None,
            )
        })
        .filter(|candidate| candidate.lint.name == LINT.name)
        .count()
}

#[test]
fn normalizes_direction_before_classifying_integer_extrema() {
    assert_eq!(reports("x < 0"), 1);
    assert_eq!(reports("0 < x"), 0);
    assert_eq!(reports("x >= 255"), 1);
    assert_eq!(reports("x >= 254"), 0);
    assert_eq!(reports("x >= 256"), 0);
    assert_eq!(reports("x >= u8::max_value()"), 0);
    assert_eq!(reports("x < u8::min_value()"), 0);
}
