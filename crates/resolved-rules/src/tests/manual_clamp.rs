use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type, Want};

fn lowers(expression: &str) -> bool {
    let source = format!("fn f(x: i32) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .any(|branch| Site::lower(&branch).is_some())
}

fn reports(expression: &str) -> bool {
    let source = format!("fn f(x: usize) {{ let _ = {expression}; }}");
    SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| Site::lower(&branch))
        .any(|site| {
            let facts = site
                .asks()
                .into_iter()
                .map(|ask| {
                    let answer = if ask.want == Want::Type {
                        Answer::Type(Type::Integer("usize".to_owned()))
                    } else {
                        Answer::Constant(whippy_evidence::Constant::Unknown)
                    };
                    Fact {
                        ask,
                        provenance: Provenance::Source,
                        answer,
                    }
                })
                .collect::<Facts>();
            site.check(&facts, BoundOrder::Strict).is_some()
        })
}

#[test]
fn nested_comparisons_must_return_their_bound_or_input() {
    assert!(lowers("if x > 10 { 10 } else if x < 3 { 3 } else { x }"));
    assert!(!lowers("if x > 10 { 10 } else if y < 3 { 3 } else { x }"));
    assert!(!lowers("if x > 3 { 10 } else if x < 3 { 3 } else { x }"));
}

#[test]
fn emits_only_after_the_bound_proof_succeeds() {
    assert!(reports("if x > 10 { 10 } else if x < 3 { 3 } else { x }"));
    assert!(!reports("if x > 3 { 10 } else if x < 3 { 3 } else { x }"));
}
