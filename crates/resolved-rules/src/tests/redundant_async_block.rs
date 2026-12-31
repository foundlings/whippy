use super::lower;
use crate::future_site::check_site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, FutureCheck, Provenance};

#[test]
fn accepts_non_move_and_move_blocks_with_one_future_expression() {
    check_site(
        "fn f() { let one = async { local.await }; }",
        lower,
        FutureCheck::Expression,
        "local",
    );
    check_site(
        "fn f() { let two = async move { local.await }; }",
        lower,
        FutureCheck::Expression,
        "local",
    );
}

#[test]
fn accepts_an_inner_async_block() {
    check_site(
        "fn f() { let one = async { async { 1 }.await }; }",
        lower,
        FutureCheck::Expression,
        "async { 1 }",
    );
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
