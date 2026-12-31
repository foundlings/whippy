use crate::string_sites::{self, Requirement, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::StringFact;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::string_add_assign",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[cfg(test)]
#[path = "tests/string_add_assign.rs"]
mod tests;

pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let assignment = ast::BinExpr::cast(node.clone())?;
    if !matches!(
        assignment.op_kind()?,
        ast::BinaryOp::Assignment { op: None }
    ) {
        return None;
    }
    let target = string_sites::peel(assignment.lhs()?)?;
    if !matches!(&target, ast::Expr::PathExpr(_)) {
        return None;
    }
    let ast::Expr::BinExpr(binary) = string_sites::peel(assignment.rhs()?)? else {
        return None;
    };
    if binary.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Add) {
        return None;
    }
    let source = string_sites::peel(binary.lhs()?)?;
    if !matches!(&source, ast::Expr::PathExpr(_)) {
        return None;
    }
    Some(Site::new(
        &LINT,
        assignment.syntax().text_range(),
        "you assigned the result of adding something to this string. Consider using `String::push_str()` instead",
        [
            Requirement::Fact(target.syntax().text_range(), StringFact::OwnedString),
            Requirement::SameLocal(target.syntax().text_range(), source.syntax().text_range()),
        ],
    ))
}
