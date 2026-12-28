//! A let initializer need not match a tuple constructor just to return a binding.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::infallible_destructuring_match",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct Destructuring {
    pub range: TextRange,
    constructor: Span,
}

impl Destructuring {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::MatchExpr::can_cast(node.kind()) {
            return None;
        }
        use crate::pattern_sites::{initializer_owner, local_range, sole_arm, unparenthesized};
        let matching = ast::MatchExpr::cast(node.clone())?;
        let local = initializer_owner(node)?;
        if !matches!(local.pat()?, ast::Pat::IdentPat(_)) {
            return None;
        }
        let arm = sole_arm(&matching)?;
        let ast::Pat::TupleStructPat(constructor) = unparenthesized(arm.pat()?)? else {
            return None;
        };
        let mut fields = constructor
            .fields()
            .filter(|pat| !matches!(pat, ast::Pat::RestPat(_)));
        let ast::Pat::IdentPat(binding) = unparenthesized(fields.next()?)? else {
            return None;
        };
        if fields.next().is_some()
            || binding
                .pat()
                .is_some_and(|pat| !matches!(pat, ast::Pat::WildcardPat(_)))
        {
            return None;
        }
        let path = forwarding_path(arm.expr()?)?;
        let output = path.as_single_name_ref()?;
        let input = binding.name()?;
        if input.text() != output.text() {
            return None;
        }
        let range = constructor.syntax().text_range();
        Some(Self {
            range: local_range(&local)?,
            constructor: Span {
                start: range.start().into(),
                end: range.end().into(),
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.constructor,
            want: Want::InfallibleTuplePattern,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Ask { span, want } = self.question();
        matches!(facts.answer(span, want), Some(Answer::Holds(true))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "you seem to be trying to use `match` to destructure a single infallible pattern",
        })
    }
}

fn forwarding_path(mut expression: ast::Expr) -> Option<ast::Path> {
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "other expressions do more than forward the binding"
        )]
        let inner = match expression {
            ast::Expr::PathExpr(path) => return path.path(),
            ast::Expr::ParenExpr(paren) => paren.expr()?,
            ast::Expr::BlockExpr(block) if block.modifier().is_none() => {
                let statements = block.stmt_list()?;
                if statements.statements().next().is_some() {
                    return None;
                }
                statements.tail_expr()?
            },
            _ => return None,
        };
        expression = inner;
    }
}

#[cfg(test)]
#[path = "tests/infallible_destructuring_match.rs"]
mod tests;
