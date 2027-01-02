use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ignored_unit_patterns",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    value: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        if statement.ty().is_some() || !matches!(statement.pat(), Some(ast::Pat::WildcardPat(_))) {
            return None;
        }
        let initializer = statement.initializer()?;
        let mut expression = initializer;
        loop {
            expression = match expression {
                ast::Expr::ParenExpr(paren) => paren.expr()?,
                ast::Expr::RefExpr(reference) if reference.raw_token().is_none() => {
                    reference.expr()?
                },
                _ => break,
            };
        }
        Some(Self {
            range: statement.pat()?.syntax().text_range(),
            value: expression.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.value, Want::Unit)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !facts.holds(self.ask().span, Want::Unit) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "matching over `()` is more explicit",
            },
            crate::SourceEdit {
                range: self.range,
                replacement: "()".to_owned(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/ignored_unit_patterns.rs"]
mod tests;
