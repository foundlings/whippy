//! Pattern tests that can use equality or `matches!`.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::equatable_if_let",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    range: TextRange,
    initializer: String,
    pattern: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let let_expr = ast::LetExpr::cast(node.clone())?;
        let pattern = let_expr.pat()?;
        if !unary(&pattern) || in_macro(node) || in_macro(pattern.syntax()) {
            return None;
        }
        let initializer = let_expr.expr()?;
        if in_macro(initializer.syntax()) {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            initializer: initializer.syntax().text().to_string(),
            pattern: pattern.syntax().text().to_string(),
        })
    }

    #[must_use]
    pub const fn range(&self) -> TextRange { self.range }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        vec![crate::ask(self.range, Want::PatternEquality)]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = crate::ask(self.range, Want::PatternEquality);
        matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(_))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this pattern matching can be expressed using equality",
        })
    }

    #[must_use]
    pub fn edit(&self, facts: &Facts) -> Option<crate::SourceEdit> {
        let ask = crate::ask(self.range, Want::PatternEquality);
        let Answer::Holds(equality) = facts.answer(ask.span, ask.want)? else { return None; };
        let replacement = if *equality {
            let pattern_text = if self.pattern.contains('{') { format!("({})", self.pattern) } else { self.pattern.clone() };
            format!("{} == {pattern_text}", self.initializer)
        } else {
            format!("matches!({}, {})", self.initializer, self.pattern)
        };
        Some(crate::SourceEdit { range: self.range, replacement })
    }
}

fn in_macro(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| ancestor.kind() == SyntaxKind::MACRO_CALL)
}

fn unary(pattern: &ast::Pat) -> bool {
    match pattern {
        ast::Pat::LiteralPat(_) | ast::Pat::PathPat(_) => true,
        ast::Pat::RefPat(value) => value.pat().is_some_and(|pat| unary(&pat)),
        ast::Pat::TuplePat(value) => value.args().all(|pat| unary(&pat)),
        ast::Pat::TupleStructPat(value) => value.args().all(|pat| unary(&pat)),
        ast::Pat::RecordPat(value) => value.record_pat_field_list().is_some_and(|fields| {
            fields.rest_pat().is_none() && fields.fields().all(|field| field.pat().is_none_or(|pat| unary(&pat)))
        }),
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/equatable_if_let.rs"]
mod tests;
