use crate::{ask, code_range, extraction::ungroup};
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasLoopBody, RangeItem},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_memcpy",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    expression: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(loop_: &ast::ForExpr) -> Option<Self> {
        let ast::Pat::IdentPat(binding) = loop_.pat()? else {
            return None;
        };
        if binding.pat().is_some() || binding.ref_token().is_some() {
            return None;
        }
        let ast::Expr::RangeExpr(range) = ungroup(loop_.iterable()?)? else {
            return None;
        };
        range.start()?;
        range.end()?;
        let statements = loop_.loop_body()?.stmt_list()?;
        let first = match statements.statements().next() {
            Some(ast::Stmt::ExprStmt(statement)) => statement.expr()?,
            Some(_) => return None,
            None => statements.tail_expr()?,
        };
        let ast::Expr::BinExpr(assignment) = ungroup(first)? else {
            return None;
        };
        if assignment.op_kind()? != (ast::BinaryOp::Assignment { op: None })
            || !matches!(ungroup(assignment.lhs()?), Some(ast::Expr::IndexExpr(_)))
            || !matches!(
                ungroup(assignment.rhs()?),
                Some(ast::Expr::IndexExpr(_) | ast::Expr::MethodCallExpr(_))
            )
            || loop_
                .syntax()
                .descendants()
                .any(|node| ast::MacroCall::can_cast(node.kind()))
        {
            return None;
        }
        Some(Self {
            range: code_range(loop_.syntax()),
            expression: loop_.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        ask(self.expression, Want::ManualMemcpy)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.ask();
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "it looks like you're manually copying between slices",
            })
    }
}

#[cfg(test)]
#[path = "tests/manual_memcpy.rs"]
mod tests;
