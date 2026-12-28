use ra_ap_syntax::{
    AstNode, Edition, TextRange,
    ast::{self, LiteralKind},
};
use whippy_evidence::{MacroOperand, Want};
use crate::{
    format_calls::{Check, delim_is_paren, question},
    output_format::parse_arguments,
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::useless_concat",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn check(
    call: &ast::MacroCall,
    range: TextRange,
    edition: Edition,
    nested: bool,
) -> Option<Check> {
    if call.path()?.syntax().text() != "concat" || !delim_is_paren(call) {
        return None;
    }
    let tree = call.token_tree()?;
    let empty = tree
        .syntax()
        .children_with_tokens()
        .filter(|part| !part.kind().is_trivia())
        .count()
        == 2;
    if !empty {
        let args = parse_arguments(&tree, edition)?.arguments;
        let argument = args.template()?;
        let literal = if let ast::Expr::Literal(literal) = argument {
            !matches!(
                literal.kind(),
                LiteralKind::CString(_) | LiteralKind::ByteString(_) | LiteralKind::Byte(_)
            )
        } else if let ast::Expr::PrefixExpr(prefix) = argument
            && prefix.op_kind() == Some(ast::UnaryOp::Neg)
        {
            matches!(prefix.expr(), Some(ast::Expr::Literal(literal))
                if matches!(literal.kind(), LiteralKind::IntNumber(_) | LiteralKind::FloatNumber(_)))
        } else {
            false
        };
        if !literal || args.args().next().is_some() {
            return None;
        }
    }
    Some(Check {
        lint: &LINT,
        message: "unneeded use of `concat!` macro",
        range,
        evidence: nested.then(|| question(range, Want::MacroOperand(MacroOperand::StandardConcat))),
    })
}

#[cfg(test)]
#[path = "tests/useless_concat.rs"]
mod tests;
