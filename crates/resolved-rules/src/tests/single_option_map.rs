use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn function_tail_map_requests_semantic_parameter_check() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "type Maybe = Option<i32>; fn f(value: Maybe) -> Maybe { { value.map(|x| x + 1) } }",
        Edition::Edition2024,
    )
    .tree();
    let function = tree
        .syntax()
        .descendants()
        .find_map(ast::Fn::cast)
        .ok_or("function missing")?;
    let site = super::Site::lower(function.syntax()).ok_or("site missing")?;
    assert_eq!(site.ask().want, Want::OptionParameterMap);
    assert_eq!(site.range, function.syntax().text_range());
    let fact = Fact {
        ask: site.ask(),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    };
    let facts: Facts = [fact].into_iter().collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn excludes_missing_return_type_non_tail_and_closure() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn no_return(value: Option<i32>) { value.map(|x| x + 1); } fn prior(value: Option<i32>) -> Option<i32> { let copy = value; copy.map(|x| x + 1) }",
        Edition::Edition2024,
    )
    .tree();
    let functions = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .collect::<Vec<_>>();
    let no_return = functions.first().ok_or("function missing")?;
    let prior = functions.get(1).ok_or("second function missing")?;
    assert!(super::Site::lower(no_return.syntax()).is_none());
    assert!(super::Site::lower(prior.syntax()).is_none());
    Ok(())
}
