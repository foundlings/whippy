use super::lower;
use crate::future_site::check_site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, FutureCheck, Provenance};

#[test]
fn requires_the_written_shape_and_semantic_evidence() {
    check_site(
        "fn f() { let one = async /* capture */ move { x.await }; let many = async move { x(); y.await }; }",
        lower,
        FutureCheck::Expression,
        "async /* capture */ move { x.await }",
    );
}

#[test]
fn accepts_a_non_move_future_local_and_a_move_future_parameter() {
    check_site(
        "fn f() { let future = async { 1 }; let wrapped = async { future.await }; }",
        lower,
        FutureCheck::Expression,
        "async { future.await }",
    );
    check_site(
        "fn f(future: impl Future<Output = u8>) { let wrapped = async move { future.await }; }",
        lower,
        FutureCheck::Expression,
        "async move { future.await }",
    );
}

#[test]
fn accepts_literal_and_awaiting_inner_async_blocks() {
    check_site(
        "fn f() { let wrapped = async { async { 1 }.await }; }",
        lower,
        FutureCheck::Expression,
        "async { async { 1 }.await }",
    );
    check_site(
        "fn f<FN, F>(f: FN) where FN: FnOnce() -> F, F: Future<Output = u8> { let wrapped = async { async { f().await + 1 }.await }; }",
        lower,
        FutureCheck::Expression,
        "async { async { f().await + 1 }.await }",
    );
}

#[test]
fn rejects_a_nested_async_block_borrowing_an_outer_value() {
    let parsed = SourceFile::parse(
        "fn f(s: String) { let wrapped = async { async { s.len() }.await }; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BlockExpr::cast)
        .filter_map(|block| lower(&block))
        .collect();
    assert!(sites.is_empty());
}

#[test]
fn rejects_multiple_statements_and_side_effecting_calls() {
    let parsed = SourceFile::parse(
        "fn f() { let many = async { future.await; 1 }; let call = async { make_future().await }; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let blocks: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BlockExpr::cast)
        .filter(|block| block.async_token().is_some())
        .collect();
    assert_eq!(blocks.len(), 2);
    assert!(blocks.iter().all(|block| lower(block).is_none()));
}

#[test]
fn requires_future_evidence_for_the_awaited_expression() {
    let parsed = SourceFile::parse(
        "fn f(future: impl IntoFuture<Output = u8>) { let wrapped = async { future.await }; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BlockExpr::cast)
        .filter_map(|block| lower(&block))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        let question = site.question();
        let facts = std::iter::once(Fact {
            ask: question,
            provenance: Provenance::Source,
            answer: Answer::Holds(false),
        })
        .collect::<Facts>();
        assert!(site.check(&facts).is_none());
    }
}
