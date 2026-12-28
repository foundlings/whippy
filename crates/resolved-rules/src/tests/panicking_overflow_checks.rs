use super::*;
use ra_ap_syntax::{Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Provenance, Type};

fn reports(expr: &str, integer: &str) -> bool {
    let source = format!("fn f() {{ let _ = {expr}; }}");
    let tree = SourceFile::parse(&source, Edition::Edition2024).tree();
    let check = || {
        let bin = tree.syntax().descendants().find_map(ast::BinExpr::cast)?;
        let site = Comparison::lower(
            &strip(bin.lhs()?)?,
            &strip(bin.rhs()?)?,
            TextRange::default(),
        )?;
        let facts: Facts = site
            .asks()
            .into_iter()
            .map(|ask| Fact {
                ask,
                provenance: Provenance::Source,
                answer: Answer::Type(Type::Integer(integer.to_owned())),
            })
            .collect();
        site.check(&facts)
    };
    check().is_some()
}

#[test]
fn only_unsigned_addition_commutes_the_repeated_operand() {
    assert!(reports("a + b < b", "u16"));
    assert!(!reports("a + b < b", "i16"));
    assert!(reports("a < a - b", "u16"));
    assert!(!reports("b < a - b", "u16"));
}
