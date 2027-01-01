use super::*;
use crate::operator_site::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn reports(expr: &str, other: &Type) -> usize {
    let source = format!("fn f() {{ let _ = {expr}; }}");
    let multiplier = source.find("x *");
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
                    answer: Answer::Type(if usize::try_from(ask.span.start).ok() == multiplier {
                        other.clone()
                    } else {
                        Type::Integer(String::from("i16"))
                    }),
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
fn requires_one_negated_literal_and_a_primitive_multiplier() {
    assert_eq!(reports("x * -1", &Type::Integer(String::from("i16"))), 1);
    assert_eq!(reports("x * -1", &Type::Other), 0);
    assert_eq!(reports("-1 * -1", &Type::Integer(String::from("i16"))), 0);
}
