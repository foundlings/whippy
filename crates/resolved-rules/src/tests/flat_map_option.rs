use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Fact, Provenance};

fn site(expression: &str) -> Option<Site> {
    let source = SourceFile::parse(expression, Edition::Edition2024);
    source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

#[test]
fn lowers_only_the_flat_map_method_identifier() -> Result<(), &'static str> {
    let found = site("fn f() { values.flat_map(mapper); }").ok_or("missing site")?;
    let text = "fn f() { values.flat_map(mapper); }";
    let start = usize::from(found.range.start());
    let end = usize::from(found.range.end());
    if text.get(start..end) != Some("flat_map") {
        return Err("site range is not the method identifier");
    }
    if found.ask().want != Want::OptionMapper {
        return Err("site asks the wrong question");
    }
    Ok(())
}

#[test]
fn requires_worker_evidence_and_replaces_only_the_method_name() -> Result<(), &'static str> {
    let source = "fn f() { values.flat_map(mapper); }";
    let found = site(source).ok_or("missing site")?;
    let facts = [Fact {
        ask: found.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    let (candidate, edit) = found.check(&facts).ok_or("missing candidate")?;
    if candidate.range != found.range
        || edit.range != found.range
        || edit.replacement != "filter_map"
    {
        return Err("candidate does not replace the method identifier");
    }
    if found.check(&Facts::default()).is_some() {
        return Err("candidate did not require worker evidence");
    }
    Ok(())
}

#[test]
fn accepts_only_written_flat_map_calls() {
    let source = SourceFile::parse(
        "fn f() { values.flat_map(mapper); values.map(mapper); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| Site::lower(call.syntax()))
        .count();
    assert_eq!(sites, 1);
}
