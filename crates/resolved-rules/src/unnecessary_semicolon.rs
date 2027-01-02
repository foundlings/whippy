use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_semicolon",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    expression: TextRange,
    enclosing_block: Option<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(
        node: &SyntaxNode,
        edition_2024: bool,
        stmt_expr_attributes: bool,
    ) -> Option<Self> {
        let statement = ast::ExprStmt::cast(node.clone())?;
        let expression = statement.expr()?;
        if !matches!(expression, ast::Expr::IfExpr(_) | ast::Expr::MatchExpr(_)) {
            return None;
        }
        if expression.attrs().next().is_some() && !stmt_expr_attributes {
            return None;
        }
        let semicolon = statement.semicolon_token()?;
        let parent = node.parent()?;
        let statements = ast::StmtList::cast(parent)?;
        let is_last = node.next_sibling().is_none() && statements.tail_expr().is_none();
        if let ast::Expr::IfExpr(branch) = &expression
            && matches!(
                branch.condition()?,
                ast::Expr::ReturnExpr(_) | ast::Expr::BreakExpr(_) | ast::Expr::ContinueExpr(_)
            )
        {
            return None;
        }
        let enclosing_block = if is_last {
            // Before edition 2024, removing a semicolon can extend temporary
            // lifetimes to the end of the block. Syntax alone cannot prove safety.
            if !edition_2024 {
                return None;
            }
            Some(
                ast::BlockExpr::cast(statements.syntax().parent()?)?
                    .syntax()
                    .text_range(),
            )
        } else {
            None
        };
        Some(Self {
            range: semicolon.text_range(),
            expression: expression.syntax().text_range(),
            enclosing_block,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![crate::ask(self.expression, Want::Unit)];
        if let Some(block) = self.enclosing_block {
            asks.push(crate::ask(block, Want::Unit));
        }
        asks
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.asks()
            .into_iter()
            .all(|ask| facts.holds(ask.span, ask.want))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "unnecessary semicolon",
            })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_semicolon.rs"]
mod tests;
