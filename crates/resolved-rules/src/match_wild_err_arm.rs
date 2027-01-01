//! Wildcard error patterns whose arm always panics.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_wild_err_arm",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
    binding: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let arm = ast::MatchArm::cast(node.clone())?;
        let pattern = arm.pat()?;
        let ast::Pat::TupleStructPat(tuple) = &pattern else {
            return None;
        };
        if tuple.path()?.syntax().text() != "Err" {
            return None;
        }
        let mut pats = tuple.fields();
        let binding = match pats.next()? {
            ast::Pat::WildcardPat(_) => "_".to_string(),
            ast::Pat::IdentPat(pat) if pat.pat().is_none() => {
                use ra_ap_syntax::ast::HasName;
                let name = pat.name()?.text().to_string();
                if !name.starts_with('_') || arm.expr()?.syntax().text().to_string().contains(&name)
                {
                    return None;
                }
                name
            },
            _ => return None,
        };
        if pats.next().is_some()
            || arm.syntax().ancestors().any(|a| {
                ast::Const::can_cast(a.kind())
                    || ast::Static::can_cast(a.kind())
                    || ast::Fn::cast(a.clone()).is_some_and(|f| f.const_token().is_some())
                    || ast::BlockExpr::cast(a).is_some_and(|b| b.const_token().is_some())
            })
        {
            return None;
        }
        let mut expr = arm.expr()?;
        while let ast::Expr::BlockExpr(block) = expr {
            let list = block.stmt_list()?;
            let mut stmts = list.statements();
            expr = match (stmts.next(), list.tail_expr()) {
                (None, Some(tail)) => tail,
                (Some(ast::Stmt::ExprStmt(stmt)), None) if stmts.next().is_none() => stmt.expr()?,
                _ => return None,
            };
        }
        let ast::Expr::MacroExpr(mac) = expr else {
            return None;
        };
        let call = mac.macro_call()?;
        let range = pattern.syntax().text_range();
        Some(Self {
            range,
            question: crate::ask(call.syntax().text_range(), Want::WildErrorPanic),
            binding,
        })
    }

    #[must_use]
    pub const fn range(&self) -> TextRange {
        self.range
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        if !matches!(
            facts.answer(self.question.span, Want::WildErrorPanic),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "wildcard matches all errors",
            },
            format!("`Err({})` matches all errors", self.binding),
        ))
    }
}

#[cfg(test)]
#[path = "tests/match_wild_err_arm.rs"]
mod tests;
