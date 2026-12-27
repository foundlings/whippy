use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn finds_explicit_lifetime_on_direct_output_reference() {
    let file = SourceFile::parse(
        "fn pair<'a>(source: &'a [u8], _: bool) -> &'a [u8] { source }",
        Edition::Edition2024,
    )
    .tree();
    let function = file.syntax().descendants().find_map(ast::Fn::cast);
    assert!(function.is_some());
    if let Some(function) = function {
        let output = function.ret_type().and_then(|output| output.ty());
        assert!(output.is_some());
        if let Some(output) = output {
            assert_eq!(super::output_references(&output).len(), 1);
            assert!(!super::output_is_opaque(&output));
        }
        let inputs = super::inputs(&function, &std::collections::BTreeSet::new());
        assert!(inputs.is_some_and(|inputs| inputs.direct.len() == 1));
        assert!(check(function.syntax()).is_some());
    }
}
