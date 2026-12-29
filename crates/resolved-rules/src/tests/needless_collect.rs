use crate::needless_collect::{self, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{NeedlessCollect, Want};

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024).tree();
    parsed
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| needless_collect::Site::lower(&call))
        .collect()
}

#[test]
fn immediate_standard_consumer_shapes_are_selected() {
    let found = sites(
        "fn f(values: &[i32]) { let _ = values.iter().collect::<Vec<_>>().len(); let _ = values.iter().collect::<Vec<_>>().is_empty(); let _ = values.iter().collect::<Vec<_>>().contains(&1); let _ = values.iter().collect::<Vec<_>>()[0]; }",
    );
    assert_eq!(
        found.iter().map(|site| site.ask().want).collect::<Vec<_>>(),
        [
            Want::NeedlessCollect(NeedlessCollect::Length),
            Want::NeedlessCollect(NeedlessCollect::Empty),
            Want::NeedlessCollect(NeedlessCollect::Contains),
            Want::NeedlessCollect(NeedlessCollect::Index),
        ]
    );
}

#[test]
fn indirect_and_custom_consumers_are_not_selected() {
    let found = sites(
        "struct Custom; impl Custom { fn len(&self) -> usize { 0 } } fn f(values: &[i32]) { let items = values.iter().collect::<Vec<_>>(); let _ = items.len(); let _ = Custom.len(); }",
    );
    assert!(found.is_empty());
}
