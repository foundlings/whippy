//! Written integer casts whose path operand must resolve to a function.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::Lint;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Wide,
    Truncating,
    AnyOnly,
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
        if cast
            .syntax()
            .ancestors()
            .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
        {
            return None;
        }
        let expression = cast.expr()?;
        if !matches!(
            &expression,
            ast::Expr::PathExpr(_) | ast::Expr::CastExpr(_) | ast::Expr::ParenExpr(_)
        ) {
            return None;
        }
        let target = cast.ty()?.syntax().text().to_string();
        let kind = match target.as_str() {
            "i8" | "u8" | "i16" | "u16" | "i32" | "u32" => Target::Truncating,
            "i64" | "u64" | "i128" | "u128" | "isize" => Target::Wide,
            "usize" => Target::AnyOnly,
            _ => return None,
        };
        if matches!(&expression, ast::Expr::PathExpr(_))
            && crate::assignment_binding::primitive(&expression).is_some()
        {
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
            Target::AnyOnly => &super::fn_to_numeric_cast_any::LINT,
        }
    }

    #[must_use]
    pub fn lints(&self) -> impl Iterator<Item = &'static Lint<'static>> {
        let existing = match self.kind {
            Target::Wide => Some(&super::fn_to_numeric_cast::LINT),
            Target::Truncating => Some(&super::fn_to_numeric_cast_with_truncation::LINT),
            Target::AnyOnly => None,
        };
        std::iter::once(&super::fn_to_numeric_cast_any::LINT).chain(existing)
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
            Target::AnyOnly => "",
        };
        format!(
            "casting function pointer `{}` to `{}`{suffix}",
            self.written, self.destination
        )
    }

    #[must_use]
    pub fn candidates(&self, facts: &Facts) -> Vec<Candidate> {
        if !matches!(
            facts.answer(self.operand, Want::FunctionPointerCast),
            Some(Answer::Holds(true))
        ) {
            return Vec::new();
        }
        let mut candidates = vec![Candidate {
            lint: &super::fn_to_numeric_cast_any::LINT,
            range: self.range,
            message: "casting a function pointer to an integer",
        }];
        let (lint, message) = match self.kind {
            Target::AnyOnly => return candidates,
            Target::Wide => (
                &super::fn_to_numeric_cast::LINT,
                "casting a function pointer to an integer",
            ),
            Target::Truncating => (
                &super::fn_to_numeric_cast_with_truncation::LINT,
                "casting a function pointer to an integer truncates the value",
            ),
        };
        candidates.push(Candidate {
            lint,
            range: self.range,
            message,
        });
        candidates
    }

    #[must_use]
    pub fn message_for(&self, lint: &Lint<'static>) -> String {
        if lint.name == super::fn_to_numeric_cast_any::LINT.name {
            return format!(
                "casting function pointer `{}` to `{}`",
                self.written, self.destination
            );
        }
        let suffix = match self.kind {
            Target::Wide | Target::AnyOnly => "",
            Target::Truncating => ", which truncates the value",
        };
        format!(
            "casting function pointer `{}` to `{}`{suffix}",
            self.written, self.destination
        )
    }

}
