//! Report immediately invoked closures with no parameters and no early exits.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_closure_call",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

use crate::assignment_syntax::Assignment;
use ra_ap_syntax::{Direction, ast::HasName};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::CallExpr::cast(node.clone())?;
    if let ast::Expr::ParenExpr(paren) = call.expr()? {
        let ast::Expr::ClosureExpr(closure) = paren.expr()? else {
            return None;
        };
        if closure.body()?.syntax().descendants().any(|child| {
            ast::ReturnExpr::can_cast(child.kind()) || ast::TryExpr::can_cast(child.kind())
        }) {
            return None;
        }
        return Some(Candidate {
            lint: &LINT,
            range: node.text_range(),
            message: "try not to call a closure in the expression where it is declared",
        });
    }
    let assignment = node.parent()?;
    let statement = ast::Stmt::cast(assignment.parent()?)?;
    let written = Assignment::statement(&statement)?;
    if !written.plain() || written.value.syntax() != node {
        return None;
    }
    let name = called_name(&call)?;
    let binding = ast::LetStmt::cast(statement.syntax().prev_sibling()?)?;
    if !binds(&binding, &name) || !matches!(binding.initializer()?, ast::Expr::ClosureExpr(_)) {
        return None;
    }
    let reused = statement
        .syntax()
        .siblings(Direction::Next)
        .skip(1)
        .take_while(|sibling| {
            !ast::LetStmt::cast(sibling.clone()).is_some_and(|later| binds(&later, &name))
        })
        .any(|sibling| {
            sibling
                .descendants()
                .filter_map(ast::CallExpr::cast)
                .any(|other| called_name(&other).is_some_and(|called| called.text() == name.text()))
        });
    if reused {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: written.range,
        message: "closure called just once immediately after it was declared",
    })
}

fn called_name(call: &ast::CallExpr) -> Option<ast::NameRef> {
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    path.path()?.as_single_name_ref()
}

fn binds(binding: &ast::LetStmt, name: &ast::NameRef) -> bool {
    matches!(binding.pat(), Some(ast::Pat::IdentPat(pat)) if pat.name().is_some_and(|id| id.text() == name.text()))
}

#[cfg(test)]
#[path = "tests/redundant_closure_call.rs"]
mod tests;
