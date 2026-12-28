//! Direct primitive equality guards can be written as literal match patterns.
use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_guards",
    groups: &["clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

fn local(expr: &ast::Expr) -> Option<ast::NameRef> {
    let ast::Expr::PathExpr(path) = expr else {
        return None;
    };
    if path.path()?.qualifier().is_some() {
        return None;
    }
    path.path()?.as_single_name_ref()
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let arm = ast::MatchArm::cast(node.clone())?;
    let guard = arm.guard()?.condition()?;
    let ast::Expr::BinExpr(binary) = guard.clone() else {
        return None;
    };
    if binary.op_kind()? != ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated: false }) {
        return None;
    }
    let left = binary.lhs()?;
    let right = binary.rhs()?;
    let binding = match (local(&left), local(&right)) {
        (Some(name), None) => name.text().to_owned(),
        (None, Some(name)) => name.text().to_owned(),
        _ => return None,
    };
    let pattern = arm.pat()?;
    let ast::Pat::IdentPat(ident) = pattern else {
        return None;
    };
    if ident.ref_token().is_some() || ident.mut_token().is_some() || ident.name()?.text() != binding
    {
        return None;
    }
    let literal = if local(&left).is_some() { right } else { left };
    let ast::Expr::Literal(value) = literal else {
        return None;
    };
    if !matches!(
        value.kind(),
        ast::LiteralKind::IntNumber(_)
            | ast::LiteralKind::FloatNumber(_)
            | ast::LiteralKind::Bool(_)
            | ast::LiteralKind::Char(_)
    ) {
        return None;
    }
    let matching = arm.syntax().ancestors().find_map(ast::MatchExpr::cast)?;
    let ast::Expr::Literal(scrutinee) = matching.expr()? else {
        return None;
    };
    if !matches!(
        scrutinee.kind(),
        ast::LiteralKind::IntNumber(_)
            | ast::LiteralKind::FloatNumber(_)
            | ast::LiteralKind::Bool(_)
            | ast::LiteralKind::Char(_)
    ) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: guard.syntax().text_range(),
        message: "redundant match guard",
    })
}

#[cfg(test)]
#[path = "tests/redundant_guards.rs"]
mod tests;
