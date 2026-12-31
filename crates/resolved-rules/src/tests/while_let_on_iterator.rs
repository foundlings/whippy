use super::lower;
use crate::iterator_steps::control;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn written_loop_shape() {
    let loop_site = |node: &SyntaxNode| lower(&ast::WhileExpr::cast(node.clone())?);
    control(
        loop_site,
        "fn run() { 'items: while let Some(x) = it.next() {} }",
        Some("'items"),
    );
    control(loop_site, "fn run() { while it.next().is_some() {} }", None);
}

#[test]
fn full_header_edits_distinguish_consumed_and_retained_locals() {
    let check = |source: &str, expected: &str| {
        let tree =
            ra_ap_syntax::SourceFile::parse(source, ra_ap_syntax::Edition::Edition2024).tree();
        let site = tree
            .syntax()
            .descendants()
            .find_map(|node| lower(&ast::WhileExpr::cast(node.clone())?));
        assert!(site.is_some_and(|site| {
            let facts = Facts::from_iter(site.questions().map(|ask| Fact {
                ask,
                provenance: Provenance::Source,
                answer: Answer::Holds(
                    !matches!(ask.want, Want::SameLocal(_)) || expected.ends_with(".by_ref()"),
                ),
            }));
            site.source_edit(&facts)
                .is_some_and(|edit| edit.replacement == expected)
        }));
    };
    check(
        "fn run() { let mut iter = [1_u8].into_iter(); while let Some(value) = iter.next() {} }",
        "for value in iter",
    );
    check(
        "fn run() { let mut retained = [1_u8].into_iter(); while let Some(value) = retained.next() {} let _ = retained.len(); }",
        "for value in retained.by_ref()",
    );
    check(
        "fn run() { 'while_items: while let Some(_) = self.next() {} }",
        "'while_items: for _ in self.by_ref()",
    );
}
