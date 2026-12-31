use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_literal_bound",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(function: &ast::Fn) -> Option<Candidate> {
    let return_type = function.ret_type()?.ty()?;
    let ast::Type::RefType(reference) = &return_type else {
        return None;
    };
    if reference.lifetime().is_some() || reference.mut_token().is_some() {
        return None;
    }
    let ast::Type::PathType(path_type) = reference.ty()? else {
        return None;
    };
    if path_type.path()?.syntax().text() != "str" {
        return None;
    }
    let body = function.body()?;
    let list = body.stmt_list()?;
    let tail = list.tail_expr()?;
    if !string_literal(&tail) {
        return None;
    }
    let has_non_literal_return = body
        .syntax()
        .descendants()
        .filter_map(ast::ReturnExpr::cast)
        .filter(|returned| belongs_to_function(returned.syntax(), function.syntax()))
        .any(|returned| returned.expr().is_none_or(|expr| !string_literal(&expr)));
    if has_non_literal_return {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: return_type.syntax().text_range(),
        message: "returning a `str` unnecessarily tied to the lifetime of arguments",
    })
}

fn string_literal(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::Literal(literal)
        if matches!(literal.kind(), ast::LiteralKind::String(_)))
}

fn belongs_to_function(node: &SyntaxNode, function: &SyntaxNode) -> bool {
    let mut parent = node.parent();
    while let Some(current) = parent {
        if current == *function {
            return true;
        }
        if ast::ClosureExpr::can_cast(current.kind()) || ast::Fn::can_cast(current.kind()) {
            return false;
        }
        parent = current.parent();
    }
    false
}

#[cfg(test)]
#[path = "tests/unnecessary_literal_bound.rs"]
mod tests;
