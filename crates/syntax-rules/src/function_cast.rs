//! Written integer casts whose path operand must resolve to a function.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::Lint;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Wide,
    Truncating,
}

pub struct Site {
    pub range: TextRange,
    operand: Span,
    written: String,
    destination: String,
    kind: Target,
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let cast = ast::CastExpr::cast(node.clone())?;
        let expression = cast.expr()?;
        if !matches!(&expression, ast::Expr::PathExpr(_)) {
            return None;
        }
        let target = cast.ty()?.syntax().text().to_string();
        let kind = match target.as_str() {
            "i8" | "u8" | "i16" | "u16" | "i32" | "u32" => Target::Truncating,
            "i64" | "u64" | "i128" | "u128" | "isize" => Target::Wide,
            _ => return None,
        };
        if crate::assignment_binding::primitive(&expression).is_some() {
            return None;
        }
        Some(Self {
            destination: target,
            written: expression.syntax().text().to_string(),
            range: cast.syntax().text_range(),
            operand: span(expression.syntax().text_range()),
            kind,
        })
    }

    #[must_use]
    pub fn lint(&self) -> &'static Lint<'static> {
        match self.kind {
            Target::Wide => &super::fn_to_numeric_cast::LINT,
            Target::Truncating => &super::fn_to_numeric_cast_with_truncation::LINT,
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.operand,
            want: Want::FunctionPointerCast,
        }
    }

    #[must_use]
    pub fn message(&self) -> String {
        let suffix = match self.kind {
            Target::Wide => "",
            Target::Truncating => ", which truncates the value",
        };
        format!(
            "casting function pointer `{}` to `{}`{suffix}",
            self.written, self.destination
        )
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !matches!(
            facts.answer(self.operand, Want::FunctionPointerCast),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        let message = match self.kind {
            Target::Wide => "casting a function pointer to an integer",
            Target::Truncating => "casting a function pointer to an integer truncates the value",
        };
        Some(Candidate {
            lint: self.lint(),
            range: self.range,
            message,
        })
    }
}
