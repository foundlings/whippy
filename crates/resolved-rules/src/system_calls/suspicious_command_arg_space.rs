use ra_ap_syntax::ast::HasArgList as _;
use super::{Questions, Site, asked, inherent};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suspicious_command_arg_space",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "arg" {
        return None;
    }
    let value = call.arg_list()?.args().next()?;
    let text = match &value {
        ast::Expr::Literal(literal) => match literal.kind() {
            ast::LiteralKind::String(text) => text,
            _ => return None,
        },
        _ => return None,
    };
    let Ok(text) = text.value() else {
        return None;
    };
    let (head, _) = text.split_once(' ')?;
    if !head.starts_with('-')
        || !head.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        })
    {
        return None;
    }
    Some(Site::new(
        &LINT,
        value.syntax().text_range(),
        "single argument that looks like it should be multiple arguments",
        Questions {
            definition: Some(asked(call.syntax().text_range(), Want::Definition)),
            receiver_type: None,
            result_type: None,
        },
        prove,
    ))
}

fn prove(facts: &Facts, asks: Questions) -> bool {
    asks.definition
        .is_some_and(|ask| inherent(facts.definition(ask.span), "process::Command", "arg"))
}

#[cfg(test)]
#[path = "tests/suspicious_command_arg_space.rs"]
mod tests;
