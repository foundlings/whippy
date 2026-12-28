//! A character literal cast whose resolved result is an eight-bit unsigned integer.
use crate::{item_span, literal_spelling};
use ra_ap_syntax::{AstNode, AstToken, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::char_lit_as_u8",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Cast {
    pub range: TextRange,
    expression: TextRange,
}

impl Cast {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let cast = ast::CastExpr::cast(node.clone())?;
        let mut operand = cast.expr()?;
        while let ast::Expr::ParenExpr(paren) = operand {
            operand = paren.expr()?;
        }
        ast::Char::cast(literal_spelling::token(operand.syntax())?)?;
        Some(Self {
            range: item_span(&literal_spelling::grouped(node))?,
            expression: node.text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.expression.start().into(),
                end: self.expression.end().into(),
            },
            want: Want::Type,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Type::Integer(name) = facts.type_of(self.ask().span)? else {
            return None;
        };
        (name == "u8").then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "casting a character literal to `u8` truncates",
        })
    }
}

#[cfg(test)]
#[path = "tests/char_lit_as_u8.rs"]
mod tests;
