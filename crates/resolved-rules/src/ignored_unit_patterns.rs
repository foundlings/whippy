use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ignored_unit_patterns",
    groups: &["clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    value: TextRange,
    pattern: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        if statement.ty().is_some()
            || !matches!(statement.pat(), Some(ast::Pat::WildcardPat(_)))
        {
            return None;
        }
        let initializer = statement.initializer()?;
        let mut pattern = String::new();
        let mut expression = initializer;
        loop {
            expression = match expression {
                ast::Expr::ParenExpr(paren) => paren.expr()?,
                ast::Expr::RefExpr(reference) => {
                    pattern.push('&');
                    if reference.mut_token().is_some() {
                        pattern.push_str("mut ");
                    }
                    reference.expr()?
                }
                _ => break,
            };
        }
        pattern.push_str("()");
        Some(Self {
            range: statement.pat()?.syntax().text_range(),
            value: expression.syntax().text_range(),
            pattern,
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.value.start().into(),
                end: self.value.end().into(),
            },
            want: Want::Unit,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if facts.answer(self.ask().span, Want::Unit) != Some(&Answer::Holds(true)) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "matching on `()` instead of `_`",
            },
            crate::SourceEdit {
                range: self.range,
                replacement: self.pattern.clone(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/ignored_unit_patterns.rs"]
mod tests;
