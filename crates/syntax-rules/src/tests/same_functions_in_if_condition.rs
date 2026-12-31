use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn detects_repeated_calls_and_call_chains_in_each_adjacent_chain() {
    let source = "struct Struct;
    impl Struct {
        fn method(&self) -> bool { true }
        fn with_argument(&self, _: u8) -> bool { true }
    }
    fn function() -> bool { true }
    fn argument(_: u8) -> bool { true }
    fn f(value: u8) {
        let object = Struct;
        let mut values = vec![1];
        if function() {} else if function() {}
        if argument(value) {} else if argument(value) {}
        if object.method() {} else if object.method() {}
        if object.with_argument(value) {} else if object.with_argument(value) {}
        if values.pop().is_none() {} else if values.pop().is_none() {}
        if values.len() == 42 {} else if values.len() == 42 {}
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
    assert_eq!(
        spans,
        [
            "function()",
            "argument(value)",
            "object.method()",
            "object.with_argument(value)",
            "values.pop().is_none()",
            "values.len() == 42",
        ]
    );
}

#[test]
fn excludes_different_arguments_receivers_call_free_conditions_macros_and_separate_ifs() {
    let source = "struct Struct;
    impl Struct { fn method(&self) -> bool { true } }
    fn argument(_: u8) -> bool { true }
    fn f(value: u8, object: Struct) {
        let other = Struct;
        if argument(value) {} else if argument(value + 1) {}
        if object.method() {} else if other.method() {}
        if value == 1 {} else if value == 1 {}
        if cfg!(unix) {} else if cfg!(windows) {}
        if argument(value) {}
        if argument(value) {}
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
    assert!(candidates.is_empty());
}
