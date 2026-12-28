use super::{Questions, Site, asked, builtin_type, inherent};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{Facts, FileIo, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::read_line_without_trim", groups: &["clippy::correctness", "clippy::all", "clippy::default"], default: Level::Deny };

pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "read_line" { return None; }
    let receiver = call.receiver()?;
    let argument = call.arg_list()?.args().next()?;
    if !argument.syntax().text().to_string().starts_with("&mut ") { return None; }
    let block = call.syntax().ancestors().find_map(ast::BlockExpr::cast)?;
    let local = argument.syntax().descendants().find_map(ast::NameRef::cast)?.text().to_string();
    let read_range = call.syntax().text_range();
    let parse = block.syntax().descendants().filter_map(ast::MethodCallExpr::cast).find(|candidate| {
        candidate.syntax().text_range().start() > read_range.end()
            && candidate.name_ref().is_some_and(|name| name.text() == "parse")
            && candidate.receiver().is_some_and(|value| value.syntax().text().to_string().trim() == local)
    })?;
    let parse_range = parse.syntax().text_range();
    let prior_use = block.syntax().descendants().filter_map(ast::NameRef::cast).any(|name| {
        let start = name.syntax().text_range().start();
        start > read_range.end() && start < parse_range.start() && name.text() == local
    });
    if prior_use { return None; }
    Some(Site::new(&LINT, parse_range, "input is parsed without trimming the line ending", Questions { definition: Some(asked(read_range, Want::Definition)), receiver_type: Some(asked(receiver.syntax().text_range(), Want::Type)), result_type: Some(asked(parse_range, Want::FileIo(FileIo::ReadLineParse))) }, prove))
}

fn prove(facts: &Facts, asks: Questions) -> bool {
    let Some(definition_ask) = asks.definition else { return false; };
    inherent(facts.definition(definition_ask.span), "io::Stdin", "read_line")
        && asks.receiver_type.is_some_and(|ask| builtin_type(facts.type_of(ask.span), "io::Stdin"))
        && asks.result_type.is_some_and(|ask| facts.holds(ask.span, ask.want))
}

#[cfg(test)]
#[path = "tests/read_line_without_trim.rs"]
mod tests;
