//! Warn when a direct standard variant check proves the following unwrap.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_unwrap",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    check: Ask,
    unwrap: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let branch = ast::IfExpr::cast(node.clone())?;
        let condition = support::plain_expr(branch.condition()?)?;
        let ast::Expr::MethodCallExpr(check) = condition else {
            return None;
        };
        let name = check.name_ref()?;
        let checked_name = name.text();
        let (check_item, unwrap_name, unwrap_item) = match checked_name {
            "is_some" => (
                StandardItem::OptionIsSome,
                "unwrap",
                StandardItem::OptionUnwrap,
            ),
            "is_ok" => (
                StandardItem::ResultIsOk,
                "unwrap",
                StandardItem::ResultUnwrap,
            ),
            "is_err" => (
                StandardItem::ResultIsErr,
                "unwrap_err",
                StandardItem::ResultUnwrapErr,
            ),
            _ => return None,
        };
        if check.arg_list()?.args().next().is_some() {
            return None;
        }
        let body = branch_value(branch.then_branch()?)?;
        let ast::Expr::MethodCallExpr(unwrapping) = body else {
            return None;
        };
        if unwrapping.name_ref()?.text() != unwrap_name
            || unwrapping.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let checked_receiver = support::plain_expr(check.receiver()?)?;
        let unwrapped_receiver = support::plain_expr(unwrapping.receiver()?)?;
        if checked_receiver.syntax().text() != unwrapped_receiver.syntax().text() {
            return None;
        }
        Some(Self {
            range: unwrapping.syntax().text_range(),
            check: support::item(&check, check_item),
            unwrap: support::item(&unwrapping, unwrap_item),
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.check, self.unwrap].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.questions().all(|ask| holds(facts, ask)) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "called `unwrap` after checking the value's variant",
        })
    }
}

fn branch_value(block: ast::BlockExpr) -> Option<ast::Expr> {
    let statements = block.stmt_list()?;
    let mut values = statements.statements();
    if let Some(statement) = values.next() {
        if values.next().is_some() || statements.tail_expr().is_some() {
            return None;
        }
        let ast::Stmt::ExprStmt(statement) = statement else {
            return None;
        };
        return statement.expr();
    }
    support::plain_expr(ast::Expr::BlockExpr(block))
}

#[cfg(test)]
#[path = "tests/unnecessary_unwrap.rs"]
mod tests;
