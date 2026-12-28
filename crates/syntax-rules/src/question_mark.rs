//! Recognize direct Option early returns that can use `?`.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem};

pub use crate::manual_let_else::QUESTION_MARK as LINT;

pub struct Site {
    pub range: TextRange,
    checks: Vec<Ask>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(local) = ast::LetStmt::cast(node.clone())
            && let Some(else_branch) = local.let_else()
        {
            let pattern = local.pat()?;
            let Some((_, option_pattern)) = support::unwrapped_binding(&pattern, "Some") else {
                return None;
            };
            let block = else_branch.block_expr()?;
            let returned = return_value(ast::Expr::BlockExpr(block))?;
            let none = support::unit_variant_ask(&returned, "None")?;
            return Some(Self {
                range: crate::pattern_sites::local_range(&local)?,
                checks: vec![option_pattern, none],
            });
        }
        let branch = ast::IfExpr::cast(node.clone())?;
        if branch.else_branch().is_some() {
            return None;
        }
        let condition = support::plain_expr(branch.condition()?)?;
        let ast::Expr::MethodCallExpr(call) = condition else {
            return None;
        };
        if call.name_ref()?.text() != "is_none" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let returned = return_value(ast::Expr::BlockExpr(branch.then_branch()?))?;
        let none = support::unit_variant_ask(&returned, "None")?;
        Some(Self {
            range: branch.syntax().text_range(),
            checks: vec![
                support::item(&call, StandardItem::OptionIsNone),
                none,
            ],
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.checks.iter().copied()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.questions().all(|ask| holds(facts, ask)) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this can be simplified with the `?` operator",
        })
    }
}

fn return_value(expression: ast::Expr) -> Option<ast::Expr> {
    let expression = crate::tail_position::unparenthesized(expression)?;
    if let ast::Expr::ReturnExpr(returning) = expression {
        return support::plain_expr(returning.expr()?);
    }
    let ast::Expr::BlockExpr(block) = expression else {
        return None;
    };
    let statements: Vec<_> = block.stmt_list()?.statements().collect();
    let [ast::Stmt::ExprStmt(statement)] = statements.as_slice() else {
        return None;
    };
    let ast::Expr::ReturnExpr(returning) = statement.expr()? else {
        return None;
    };
    support::plain_expr(returning.expr()?)
}

#[cfg(test)]
#[path = "tests/question_mark.rs"]
mod tests;
