//! A continue at the end of its own loop, or alone in a removable branch.
use crate::tail_position::{self, Boundary, Position};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_continue",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn same_label(transfer: &ast::ContinueExpr, label: Option<&ast::Label>) -> bool {
    transfer.lifetime().is_none_or(|target| {
        label
            .and_then(ast::Label::lifetime)
            .is_some_and(|own| own.text() == target.text())
    })
}

fn sole_continue(block: &ast::BlockExpr) -> Option<ast::ContinueExpr> {
    let list = block.stmt_list()?;
    let mut statements = list.statements();
    match (statements.next(), statements.next(), list.tail_expr()) {
        (None, _, Some(ast::Expr::ContinueExpr(transfer))) => Some(transfer),
        (Some(ast::Stmt::ExprStmt(statement)), None, None) => {
            let ast::Expr::ContinueExpr(transfer) = statement.expr()? else {
                return None;
            };
            Some(transfer)
        },
        _ => None,
    }
}

fn redundant_branch(condition: &ast::IfExpr) -> Option<Candidate> {
    let alternative = condition.else_branch()?;
    let owner = condition.syntax().parent()?;
    let list = ast::StmtList::cast(if ast::ExprStmt::can_cast(owner.kind()) {
        owner.parent()?
    } else {
        owner
    })?;
    let loop_body = list.syntax().parent()?;
    let boundary = tail_position::loop_body(&loop_body.parent()?, &loop_body)?;
    let matches = |block: &ast::BlockExpr| {
        sole_continue(block).is_some_and(|transfer| same_label(&transfer, boundary.label.as_ref()))
    };
    let (range, message) = if let ast::ElseBranch::Block(block) = &alternative
        && matches(block)
    {
        (
            block.syntax().text_range(),
            "this `else` block is redundant",
        )
    } else if condition.then_branch().as_ref().is_some_and(matches) {
        (
            condition.syntax().text_range(),
            "there is no need for an explicit `else` block for this `if` expression",
        )
    } else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range,
        message,
    })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if let Some(condition) = ast::IfExpr::cast(node.clone()) {
        return redundant_branch(&condition);
    }
    let transfer = ast::ContinueExpr::cast(node.clone())?;
    let Boundary::Loop(boundary) = tail_position::boundary(node, Position::UnitTransfer)? else {
        return None;
    };
    if !same_label(&transfer, boundary.label.as_ref()) {
        return None;
    }
    for ancestor in node.ancestors().skip(1) {
        if ast::LoopExpr::can_cast(ancestor.kind())
            || ast::WhileExpr::can_cast(ancestor.kind())
            || ast::ForExpr::can_cast(ancestor.kind())
        {
            break;
        }
        if ast::IfExpr::cast(ancestor)
            .is_some_and(|condition| redundant_branch(&condition).is_some())
        {
            return None;
        }
    }
    let start = transfer.continue_token()?.text_range();
    Some(Candidate {
        lint: &LINT,
        range: start.cover(node.text_range()),
        message: "this `continue` expression is redundant",
    })
}

#[cfg(test)]
#[path = "tests/needless_continue.rs"]
mod tests;
