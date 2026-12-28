use crate::iterator_map_site::Method;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_filter_map",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let map = ast::MethodCallExpr::cast(node.clone())?;
    let map_method = Method::named(&map, "map")?;
    let filter = ast::MethodCallExpr::cast(map.receiver()?.syntax().clone())?;
    let filter_method = Method::named(&filter, "filter")?;
    let filter_closure = ast::ClosureExpr::cast(filter_method.argument()?.syntax().clone())?;
    let map_closure = ast::ClosureExpr::cast(map_method.argument()?.syntax().clone())?;
    let filter_name = filter_closure
        .param_list()?
        .params()
        .next()?
        .pat()?
        .syntax()
        .text()
        .to_string();
    let map_name = map_closure
        .param_list()?
        .params()
        .next()?
        .pat()?
        .syntax()
        .text()
        .to_string();
    let predicate = filter_closure.body()?.syntax().text().to_string();
    let output = map_closure.body()?.syntax().text().to_string();
    let (filter_call, filter_input) = call_before(&predicate, ".is_some()")?;
    let (map_call, map_input) = call_before(&output, ".unwrap()")?;
    let filter_input = filter_input.trim_start_matches('*');
    let map_input = map_input.trim_start_matches('*');
    (filter_call == map_call
        && filter_input == filter_name
        && map_input == map_name)
        .then_some(Candidate {
            lint: &LINT,
            range: TextRange::new(
                filter.syntax().text_range().start(),
                map.syntax().text_range().end(),
            ),
            message: "this `.filter().map()` can be written more simply with `.filter_map()`",
        })
}

fn call_before<'a>(source: &'a str, suffix: &str) -> Option<(&'a str, &'a str)> {
    let call = source.strip_suffix(suffix)?;
    let (name, input) = call.split_once('(')?;
    Some((name.trim(), input.strip_suffix(')')?.trim()))
}

#[cfg(test)]
#[path = "tests/manual_filter_map.rs"]
mod tests;
