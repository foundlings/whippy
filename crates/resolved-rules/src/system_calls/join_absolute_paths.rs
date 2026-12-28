use ra_ap_syntax::ast::HasArgList as _;
use super::{Questions, Site, asked, builtin_path_type};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::join_absolute_paths",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "join" {
        return None;
    }
    let receiver = call.receiver()?;
    let argument = call.arg_list()?.args().next()?;
    let text = match &argument {
        ast::Expr::Literal(literal) => match literal.kind() {
            ast::LiteralKind::String(text) => text,
            _ => return None,
        },
        _ => return None,
    };
    let Ok(text) = text.value() else {
        return None;
    };
    if !text.starts_with('/') && !text.starts_with('\\') {
        return None;
    }
    Some(Site::new(
        &LINT,
        argument.syntax().text_range(),
        "argument to `Path::join` starts with a path separator",
        Questions {
            definition: Some(asked(call.syntax().text_range(), Want::Definition)),
            receiver_type: Some(asked(receiver.syntax().text_range(), Want::Type)),
            result_type: None,
        },
        prove,
    ))
}

fn prove(facts: &Facts, asks: Questions) -> bool {
    asks.definition.is_some_and(|ask| matches!(facts.definition(ask.span), Some(whippy_evidence::Definition::Method { owner: whippy_evidence::Owner::Inherent { origin: whippy_evidence::Origin::Builtin, path }, name }) if (path == "path::Path" || path == "path::PathBuf") && name == "join"))
        && asks.receiver_type.is_some_and(|ask| builtin_path_type(facts.type_of(ask.span), &["path::Path", "path::PathBuf"]))
}

#[cfg(test)]
#[path = "tests/join_absolute_paths.rs"]
mod tests;
