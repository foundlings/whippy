use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::Lint;

/// One written extraction with a rule-specific proof requested from the worker.
pub struct Site {
    expression: TextRange,
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    want: Want,
    message: &'static str,
}

impl Site {
    pub(crate) fn new(
        call: &ast::MethodCallExpr,
        primary: &SyntaxNode,
        lint: &'static Lint<'static>,
        want: Want,
        message: &'static str,
    ) -> Self {
        Self {
            expression: call.syntax().text_range(),
            range: TextRange::new(
                code_range(primary).start(),
                call.syntax().text_range().end(),
            ),
            lint,
            want,
            message,
        }
    }

    pub(crate) fn macro_argument(
        query: &SyntaxNode,
        primary: TextRange,
        lint: &'static Lint<'static>,
        want: Want,
        message: &'static str,
    ) -> Self {
        Self {
            expression: query.text_range(),
            range: primary,
            lint,
            want,
            message,
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.expression, self.want)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: self.lint,
                range: self.range,
                message: self.message,
            })
    }
}

pub(crate) fn ungroup(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expr {
        expr = group.expr()?;
    }
    Some(expr)
}

#[cfg(test)]
pub(crate) fn control(
    lower: impl Fn(&ast::MethodCallExpr) -> Option<Site>,
    source: &str,
    expected: Option<(Want, &str)>,
) {
    use ra_ap_syntax::{Edition, SourceFile};
    use whippy_evidence::{Answer, Fact, Provenance};
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let candidates: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| lower(&call))
        .collect();
    if let Some((want, primary)) = expected {
        assert_eq!(candidates.len(), 1);
        for site in candidates {
            let question = site.question();
            assert_eq!(question.want, want);
            assert_eq!(Some(usize::from(site.range.start())), source.rfind(primary));
            assert!(site.check(&Facts::default()).is_none());
            let facts = std::iter::once(Fact {
                ask: question,
                provenance: Provenance::Source,
                answer: Answer::Holds(true),
            })
            .collect();
            assert!(site.check(&facts).is_some());
        }
    } else {
        assert!(candidates.is_empty());
    }
}
