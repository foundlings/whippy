//! Direct written tuple/array conversions assembled from ordered projections.
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

use crate::msrv::{self, Msrv};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::tuple_array_conversions",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    span: Span,
    tuple_to_array: bool,
    msrv: Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let expression = ast::Expr::cast(node.clone())?;
        if expression
            .syntax()
            .ancestors()
            .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
        {
            return None;
        }
        let msrv = msrv::inherited(node)?;
        if matches!(msrv, Msrv::Explicit(major, minor) if (major, minor) < (1, 71)) {
            return None;
        }
        let elements = match &expression {
            ast::Expr::ArrayExpr(array) if array.semicolon_token().is_none() => {
                array.exprs().collect::<Vec<_>>()
            },
            ast::Expr::TupleExpr(tuple) => tuple.fields().collect::<Vec<_>>(),
            _ => return None,
        };
        if elements.is_empty() || elements.len() > 12 {
            return None;
        }
        let first = elements.first()?;
        if !elements
            .iter()
            .all(|value| matches!(value, ast::Expr::PathExpr(_)))
        {
            let (base, first_index, tuple_source) = projection(first)?;
            if first_index != 0 || !matches!(base, ast::Expr::PathExpr(_)) {
                return None;
            }
            for (expected, element) in elements.iter().enumerate() {
                let (current_base, index, current_tuple_source) = projection(element)?;
                if index != expected
                    || current_tuple_source != tuple_source
                    || current_base.syntax().text() != base.syntax().text()
                {
                    return None;
                }
            }
        }
        let range = expression.syntax().text_range();
        Some(Self {
            range,
            span: Span {
                start: range.start().into(),
                end: range.end().into(),
            },
            tuple_to_array: matches!(expression, ast::Expr::ArrayExpr(_)),
            msrv,
        })
    }

    #[must_use]
    pub fn supports_msrv(&self, config: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self.msrv {
            Msrv::Explicit(major, minor) => (major, minor) >= (1, 71),
            Msrv::Unspecified => match config {
                Some(version) => msrv::parse(version).is_some_and(|version| version >= (1, 71)),
                None => manifest.is_none_or(|version| version >= (1, 71)),
            },
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.span,
            want: Want::TupleArrayConversion,
        }
    }

    #[must_use]
    pub fn candidate(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.span, Want::TupleArrayConversion),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: if self.tuple_to_array {
                "it looks like you're trying to convert a tuple to an array"
            } else {
                "it looks like you're trying to convert an array to a tuple"
            },
        })
    }
}

fn projection(expression: &ast::Expr) -> Option<(ast::Expr, usize, bool)> {
    match expression {
        ast::Expr::FieldExpr(field) => {
            let Ok(index) = field.name_ref()?.text().parse::<usize>() else {
                return None;
            };
            Some((field.expr()?, index, true))
        },
        ast::Expr::IndexExpr(index) => {
            let ast::Expr::Literal(literal) = index.index()? else {
                return None;
            };
            let ast::LiteralKind::IntNumber(number) = literal.kind() else {
                return None;
            };
            let Ok(value) = number.value() else {
                return None;
            };
            let Ok(position) = usize::try_from(value) else {
                return None;
            };
            Some((index.base()?, position, false))
        },
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/tuple_array_conversions.rs"]
mod tests;
