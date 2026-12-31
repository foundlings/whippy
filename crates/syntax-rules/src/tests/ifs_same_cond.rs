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

#[test]
fn repeated_contains_requires_an_immutable_local_string_and_literal_argument() {
    let source = r#"fn f(parameter: String) {
        let text = String::from("needle");
        if text.contains("needle") {} else if text.contains("needle") {}
        if parameter.contains("needle") {} else if parameter.contains("needle") {}
        let mut changing = String::from("needle");
        if changing.contains("needle") {} else if changing.contains("needle") {}
        if text.contains("needle") {} else if text.contains("other") {}
        if text.contains(&String::from("needle")) {} else if text.contains(&String::from("needle")) {}
    }
    mod shadowed {
        struct String;
        impl String {
            fn from(_: &str) -> Self { Self }
            fn contains(&self, _: &str) -> bool { true }
        }
        fn f() {
            let text = String::from("needle");
            if text.contains("needle") {} else if text.contains("needle") {}
        }
    }"#;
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
    assert_eq!(spans, ["text.contains(\"needle\")"]);
}
