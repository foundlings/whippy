use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::Want;

#[test]
fn accepts_constant_fill_on_typed_primitive_parameter_only() {
    let source = SourceFile::parse(
        "fn run(slice: &mut [u8; 4], values: &mut [String; 4]) { for slot in slice { *slot = 0; } for slot in values { *slot = String::new(); } }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::ForExpr::cast(node).and_then(|loop_| Site::lower(&loop_)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
}

#[test]
fn asks_about_complete_array_fills_and_stable_copy_values() {
    let source = SourceFile::parse(
        "fn run(values: &mut [u8; 4]) { let fill = 7; for index in 0..values.len() { values[index] = fill; } for slot in values { *slot = 0; } }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::ForExpr::cast(node).and_then(|loop_| Site::lower(&loop_)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(
        sites
            .iter()
            .all(|site| site.ask().want == Want::ManualSliceFill)
    );
}


#[test]
fn builds_full_loop_fill_edits_and_marks_comment_bodies_for_review() {
    let source = SourceFile::parse(
        "fn run(values: &mut [u8; 4]) { for index in 0..values.len() { values[index] = 7; } for slot in values { *slot = 8; } for slot in values { /* reason */ *slot = 9; } for index in 1..values.len() { values[index] = 1; } for index in 0..values.len() { values[index] = make_value(); } } fn make_value() -> u8 { 0 }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::ForExpr::cast(node).and_then(|loop_| Site::lower(&loop_)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    assert_eq!(sites[0].replacement(), ("values.fill(7);", false));
    assert_eq!(sites[1].replacement(), ("values.fill(8);", false));
    assert_eq!(sites[2].replacement(), ("values.fill(9);", true));
}
