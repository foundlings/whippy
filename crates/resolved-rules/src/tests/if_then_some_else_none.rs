use super::lower;
use crate::option_transform::control;
use ra_ap_syntax::AstNode;
use whippy_evidence::{StandardVariant, Want};

#[test]
fn written_option_variants_request_resolution() {
    control(
        |node| {
            ra_ap_syntax::ast::IfExpr::cast(node.clone())
                .and_then(|_| lower(node))
                .into_iter()
                .collect()
        },
        "fn example(enabled: bool) { if enabled { Some(1) } else { None }; }",
        "fn example(enabled: bool) { if enabled { Some(1) } else { other_none() }; }",
        "if enabled",
        Want::StandardVariant(StandardVariant::OptionSome),
    );
}

#[test]
fn accepts_statements_and_rejects_control_flow_and_other_shapes() {
    let positives = [
        "fn f(b: bool) { if b { let value = 1; Some(value) } else { None }; }",
        "fn f(b: bool) { if b { Some(1) } else { None }; }",
    ];
    for source in positives {
        assert_eq!(count(source), 1, "{source}");
    }
    let negatives = [
        "fn f(b: bool) { if b { Some(1) } else if !b { Some(2) } else { None }; }",
        "fn f(b: bool) { if b { Some(1) } else { log(); None }; }",
        "fn f(b: bool, x: Option<()>) { if b { x?; Some(1) } else { None }; }",
        "const fn f(b: bool) -> Option<u8> { if b { Some(1) } else { None } }",
        "fn f(b: bool) { if b { None } else { Some(1) }; }",
        "fn f(b: bool) { if b { Some(1) } else { other_none() }; }",
        "macro_rules! generated { ($b:expr) => { if $b { Some(1) } else { None } }; }",
    ];
    for source in negatives {
        assert_eq!(count(source), 0, "{source}");
    }
    let old_msrv = ra_ap_syntax::SourceFile::parse(
        "#[clippy::msrv = \"1.49\"] fn f(b: bool) { if b { Some(1) } else { None }; }",
        ra_ap_syntax::Edition::Edition2024,
    );
    let site = old_msrv.tree().syntax().descendants().find_map(|node| {
        ra_ap_syntax::ast::IfExpr::can_cast(node.kind())
            .then(|| lower(&node))
            .flatten()
    });
    assert!(site.is_some_and(|candidate| !candidate.available(None, None)));
}

fn count(source: &str) -> usize {
    let parsed = ra_ap_syntax::SourceFile::parse(source, ra_ap_syntax::Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ra_ap_syntax::ast::IfExpr::can_cast(node.kind()) && lower(node).is_some())
        .count()
}
