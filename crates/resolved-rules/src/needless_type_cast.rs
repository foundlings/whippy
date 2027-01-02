use crate::{SourceEdit, ask, cast_lossless::fixed_integer};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_type_cast",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone)]
pub struct Site {
    pub range: TextRange,

    initializer: Initializer,
    source: &'static str,
    target_question: Ask,
}

#[derive(Clone)]
enum Initializer {
    Coercible { magnitude: u128, negative: bool },
    Fixed { range: TextRange, source: String },
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        if statement
            .syntax()
            .ancestors()
            .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
        {
            return None;
        }
        let ast::Pat::IdentPat(binding) = statement.pat()? else {
            return None;
        };
        if binding.ref_token().is_some()
            || binding.pat().is_some()
            || statement.let_else().is_some()
        {
            return None;
        }
        let ty = statement.ty()?;
        let source = ty.syntax().text().to_string();
        let source_name = match source.as_str() {
            "i8" => "i8",
            "i16" => "i16",
            "i32" => "i32",
            "i64" => "i64",
            "i128" => "i128",
            "u8" => "u8",
            "u16" => "u16",
            "u32" => "u32",
            "u64" => "u64",
            "u128" => "u128",
            "isize" => "isize",
            "usize" => "usize",
            _ => return None,
        };
        let initializer = literal_initializer(statement.initializer()?)?;
        let question = ask(statement.syntax().text_range(), Want::IntegerCastTarget);
        Some(Self {
            range: ty.syntax().text_range(),

            initializer,
            source: source_name,
            target_question: question,
        })
    }

    #[must_use]
    pub fn message(&self, target: &str) -> String {
        format!(
            "this binding is defined as `{}` but is always cast to `{target}`",
            self.source
        )
    }

    #[must_use]
    pub fn target_question(&self) -> Ask {
        self.target_question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, SourceEdit)> {
        let Answer::Type(target @ Type::Integer(_)) =
            facts.answer(self.target_question.span, self.target_question.want)?
        else {
            return None;
        };
        let Type::Integer(target_name) = target else {
            return None;
        };
        if target_name == self.source || !self.fits(target) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "this binding is always cast to another integer type",
            },
            SourceEdit {
                range: self.range,
                replacement: target_name.clone(),
            },
        ))
    }

    #[must_use]
    pub fn initializer_edit(&self, target: &str) -> Option<SourceEdit> {
        let Initializer::Fixed { range, source } = &self.initializer else {
            return None;
        };
        Some(SourceEdit {
            range: *range,
            replacement: format!("{source} as {target}"),
        })
    }

    fn fits(&self, target: &Type) -> bool {
        let Type::Integer(name) = target else {
            return false;
        };
        let Initializer::Coercible {
            magnitude,
            negative,
        } = self.initializer
        else {
            return true;
        };
        let (sign, bits) = if let Some((sign, bits)) = fixed_integer(target) {
            (sign, bits)
        } else {
            match name.as_str() {
                // The smallest pointer width supported by Rust is 16 bits.
                // A portable suggestion must fit that target as well.
                "usize" => (crate::cast_lossless::Signedness::Unsigned, 16),
                "isize" => (crate::cast_lossless::Signedness::Signed, 16),
                _ => return false,
            }
        };
        if negative {
            if sign == crate::cast_lossless::Signedness::Unsigned {
                return false;
            }
            return magnitude <= (1_u128 << (bits - 1));
        }
        match sign {
            crate::cast_lossless::Signedness::Unsigned => {
                bits == 128 || magnitude < (1_u128 << bits)
            },
            crate::cast_lossless::Signedness::Signed => magnitude < (1_u128 << (bits - 1)),
        }
    }
}

fn literal_initializer(expression: ast::Expr) -> Option<Initializer> {
    if let Some((magnitude, negative)) = unsuffixed_integer(&expression) {
        return Some(Initializer::Coercible {
            magnitude,
            negative,
        });
    }
    match &expression {
        ast::Expr::BinExpr(binary)
            if binary.op_kind() == Some(ast::BinaryOp::ArithOp(ast::ArithOp::Add)) =>
        {
            let (left, false) = unsuffixed_integer(&binary.lhs()?)? else {
                return None;
            };
            let (right, false) = unsuffixed_integer(&binary.rhs()?)? else {
                return None;
            };
            return Some(Initializer::Coercible {
                magnitude: left.checked_add(right)?,
                negative: false,
            });
        },
        ast::Expr::Literal(literal) if suffixed(literal) => {},
        ast::Expr::PrefixExpr(prefix)
            if prefix.op_kind() == Some(ast::UnaryOp::Neg)
                && matches!(prefix.expr()?,ast::Expr::Literal(ref literal) if suffixed(literal)) =>
            {},
        ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_) | ast::Expr::PathExpr(_) => {},
        _ => return None,
    }
    Some(Initializer::Fixed {
        range: expression.syntax().text_range(),
        source: expression.syntax().text().to_string(),
    })
}

fn suffixed(literal: &ast::Literal) -> bool {
    matches!(literal.kind(),ast::LiteralKind::IntNumber(number) if number.suffix().is_some())
}

fn unsuffixed_integer(expression: &ast::Expr) -> Option<(u128, bool)> {
    let (expression, negative) = if let ast::Expr::PrefixExpr(prefix) = expression {
        if prefix.op_kind()? != ast::UnaryOp::Neg {
            return None;
        }
        (prefix.expr()?, true)
    } else {
        (expression.clone(), false)
    };
    let ast::Expr::Literal(literal) = expression else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    if number.suffix().is_some() {
        return None;
    }
    Some((number.value().ok()?, negative))
}

#[cfg(test)]
#[path = "tests/needless_type_cast.rs"]
mod tests;
