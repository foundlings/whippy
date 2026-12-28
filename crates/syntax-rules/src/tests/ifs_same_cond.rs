use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn distinct_groups_have_one_first_site_and_calls_remain_unproven() {
    let source = "fn f() {
        if a == 1 {} else if b == 3 {} else if a == 1 {} else if a == 1 {} else if b == 3 {}
        if pop() == 2 {} else if pop() == 2 {}
    }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let mut candidates = Vec::new();
    for branch in parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
    {
        super::check(&branch, &mut candidates);
    }
    let spans: Vec<_> = candidates
        .iter()
        .map(|candidate| {
            parsed
                .tree()
                .syntax()
                .text()
                .slice(candidate.range)
                .to_string()
        })
        .collect();
    assert_eq!(spans, ["a == 1", "b == 3"]);
}
