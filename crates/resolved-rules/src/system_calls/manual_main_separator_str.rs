use super::{Questions, Site, asked};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{Facts, FileIo, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_main_separator_str",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub fn lower(
    node: &ra_ap_syntax::SyntaxNode,
    supports: &impl Fn((u32, u32)) -> bool,
) -> Option<Site> {
    if !super::supported(supports, (1, 68)) {
        return None;
    }
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "to_string"
        || !call
            .receiver()?
            .syntax()
            .descendants()
            .filter_map(ast::NameRef::cast)
            .any(|name| name.text() == "MAIN_SEPARATOR")
    {
        return None;
    }
    let reference = call.syntax().ancestors().find_map(ast::RefExpr::cast)?;
    let range = call.syntax().text_range();
    Some(Site::new(
        &LINT,
        reference.syntax().text_range(),
        "taking a reference on `std::path::MAIN_SEPARATOR` conversion to `String`",
        Questions {
            definition: Some(asked(range, Want::FileIo(FileIo::MainSeparator))),
            receiver_type: None,
            result_type: None,
        },
        prove,
    ))
}

fn prove(facts: &Facts, asks: Questions) -> bool {
    asks.definition
        .is_some_and(|ask| facts.holds(ask.span, ask.want))
}

#[cfg(test)]
#[path = "tests/manual_main_separator_str.rs"]
mod tests;
