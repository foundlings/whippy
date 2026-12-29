use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::Want;

#[test]
fn asks_for_opposite_boolean_constants_on_ignored_standard_shapes() {
    let source = SourceFile::parse(
        "fn f(result: Result<i32, i32>, flag: bool) {\n\
            result.map_or(false, |_| true);\n\
            result.map_or(NO, |_: i32| YES);\n\
            result.map_or_else(|_| false, |_| true);\n\
            result.map_or_else(|_| YES, |_: i32| NO);\n\
            result.map_or(false, |value| flag);\n\
        }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .flat_map(|call| super::lower(&call))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 8);
    for site in sites {
        let asks = site.questions().collect::<Vec<_>>();
        assert_eq!(asks.len(), 3);
        assert!(asks.iter().any(|ask| matches!(ask.want, Want::Definition)));
        assert_eq!(
            asks.iter()
                .filter(|ask| matches!(ask.want, Want::BooleanConstant(_)))
                .count(),
            2
        );
    }
}

#[test]
fn rejects_payload_parameters_and_non_boolean_closure_shapes() {
    let source = SourceFile::parse(
        "fn f(result: Result<i32, i32>) {\n\
            result.map_or(false, |value| value > 0);\n\
            result.map_or_else(|| false, |_| true);\n\
            result.map_or_else(|_| false, |value| value > 0);\n\
        }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .flat_map(|call| super::lower(&call))
        .collect::<Vec<_>>();
    assert!(sites.is_empty());
}
