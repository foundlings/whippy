//! Detect the direct self-comparison shape in a written PartialEq implementation.
use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unconditional_recursion",
    groups: &["clippy::suspicious", "clippy::default"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let function = ast::Fn::cast(node.clone())?;
    let name = function.name()?;
    if name.text() != "eq" && name.text() != "ne" {
        return None;
    }
    let implementation = ast::Impl::cast(node.parent()?.parent()?)?;
    let ast::Type::PathType(trait_type) = implementation.trait_()? else {
        return None;
    };
    if trait_type.path()?.segment()?.name_ref()?.text() != "PartialEq" {
        return None;
    }
    let parameters = function.param_list()?;
    parameters.self_param()?;
    let mut operands = parameters.params();
    let ast::Pat::IdentPat(binding) = operands.next()?.pat()? else {
        return None;
    };
    if operands.next().is_some() || binding.pat().is_some() || binding.ref_token().is_some() {
        return None;
    }
    let operand = binding.name()?;
    let statements = function.body()?.stmt_list()?;
    let ast::Expr::BinExpr(binary) =
        crate::tail_position::unparenthesized(statements.tail_expr()?)?
    else {
        return None;
    };
    let expected = if name.text() == "eq" { "==" } else { "!=" };
    if binary.op_token()?.text() != expected
        || binary.lhs()?.syntax().text() != "self"
        || binary.rhs()?.syntax().text() != operand.text()
    {
        return None;
    }
    for statement in statements.statements() {
        if let ast::Stmt::LetStmt(local) = &statement
            && local
                .pat()?
                .syntax()
                .descendants()
                .filter_map(ast::IdentPat::cast)
                .any(|pat| pat.name().is_some_and(|name| name.text() == operand.text()))
        {
            return None;
        }
        if statement.syntax().descendants().any(|child| {
            ast::IfExpr::can_cast(child.kind())
                || ast::MatchExpr::can_cast(child.kind())
                || ast::ReturnExpr::can_cast(child.kind())
        }) {
            return None;
        }
    }
    Some(Candidate {
        lint: &LINT,
        range: function.fn_token()?.text_range(),
        message: "function cannot return without recursing",
    })
}

#[cfg(test)]
#[path = "tests/unconditional_recursion.rs"]
mod tests;
