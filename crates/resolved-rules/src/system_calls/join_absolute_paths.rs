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
            ast::LiteralKind::ByteString(_)
            | ast::LiteralKind::CString(_)
            | ast::LiteralKind::IntNumber(_)
            | ast::LiteralKind::FloatNumber(_)
            | ast::LiteralKind::Char(_)
            | ast::LiteralKind::Byte(_)
            | ast::LiteralKind::Bool(_) => return None,
        },
        ast::Expr::ArrayExpr(_)
        | ast::Expr::AsmExpr(_)
        | ast::Expr::AwaitExpr(_)
        | ast::Expr::BecomeExpr(_)
        | ast::Expr::BinExpr(_)
        | ast::Expr::BlockExpr(_)
        | ast::Expr::BreakExpr(_)
        | ast::Expr::CallExpr(_)
        | ast::Expr::CastExpr(_)
        | ast::Expr::CfgPredExpr(_)
        | ast::Expr::ClosureExpr(_)
        | ast::Expr::ContinueExpr(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::ForExpr(_)
        | ast::Expr::FormatArgsExpr(_)
        | ast::Expr::IfExpr(_)
        | ast::Expr::IncludeBytesExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::LetExpr(_)
        | ast::Expr::LoopExpr(_)
        | ast::Expr::MacroExpr(_)
        | ast::Expr::MatchExpr(_)
        | ast::Expr::MethodCallExpr(_)
        | ast::Expr::OffsetOfExpr(_)
        | ast::Expr::ParenExpr(_)
        | ast::Expr::PathExpr(_)
        | ast::Expr::PrefixExpr(_)
        | ast::Expr::RangeExpr(_)
        | ast::Expr::RecordExpr(_)
        | ast::Expr::RefExpr(_)
        | ast::Expr::ReturnExpr(_)
        | ast::Expr::TryExpr(_)
        | ast::Expr::TupleExpr(_)
        | ast::Expr::UnderscoreExpr(_)
        | ast::Expr::WhileExpr(_)
        | ast::Expr::YeetExpr(_)
        | ast::Expr::YieldExpr(_) => return None,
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
