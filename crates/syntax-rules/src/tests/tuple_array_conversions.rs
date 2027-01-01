use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn count(source: &str) -> usize {
    let parsed = SourceFile::parse(source, Edition::Edition2024).tree();
    parsed
        .syntax()
        .descendants()
        .filter(|node| {
            ast::ArrayExpr::can_cast(node.kind()) || ast::TupleExpr::can_cast(node.kind())
        })
        .filter_map(|node| super::Site::lower(&node))
        .count()
}

#[test]
fn selects_ordered_direct_projection_expressions() {
    assert_eq!(
        count("fn f(x: (u8, u8), y: &[u8; 2]) { let _ = [x.0, x.1]; let _ = (y[0], y[1]); }"),
        2
    );
}

#[test]
fn rejects_reordered_repeated_mixed_and_non_projection_inputs() {
    assert_eq!(
        count(
            "fn f(x: (u8, u8), y: (u8, u8), a: [u8; 2]) { let _ = [x.1, x.0]; let _ = [x.0, x.0]; let _ = [x.0, y.1]; let _ = (a[1], a[0]); }"
        ),
        0
    );
}

#[test]
fn rejects_wrong_index_lengths_and_low_msrv() {
    assert_eq!(
        count(
            "#[clippy::msrv = \"1.70.0\"] fn f(x: [u8; 2]) { let _ = (x[0], x[1]); } fn g(x: [u8; 2]) { let _ = (x[0], x[2]); }"
        ),
        0
    );
}

#[test]
fn vector_indexing_requires_a_worker_answer_before_reporting() {
    let source = "fn f(v: Vec<u8>) { let _ = (v[0], v[1]); }";
    let parsed = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites = parsed
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    assert!(
        sites
            .iter()
            .all(|site| site.candidate(&whippy_evidence::Facts::default()).is_none())
    );
}
