//! Direct casts of resolved function items to written primitive integers.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "rustc::function_casts_as_integer",
    groups: &[],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    operand: Span,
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
        if !matches!(expression, ast::Expr::PathExpr(_)) {
            return None;
        }
        let target = cast.ty()?;
        let ast::Type::PathType(target_path) = &target else {
            return None;
        };
        let _path = target_path.path()?;
        let operand = span(expression.syntax().text_range());
        let start = u32::from(operand.end).checked_add(1)?;
        let end = target.syntax().text_range().end();
        Some(Self {
            range: TextRange::new(start.into(), end),
            operand,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.operand,
            want: Want::FunctionItemCast,
        }
    }

    #[must_use]
    pub fn candidate(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.operand, Want::FunctionItemCast),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "casting a function into an integer",
        })
    }
}

#[cfg(test)]
#[path = "tests/function_item_cast.rs"]
mod tests;
