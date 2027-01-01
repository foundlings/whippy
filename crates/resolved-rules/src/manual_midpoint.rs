use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, Expr, LiteralKind},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::{operator_site::location, operator_value::strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_midpoint",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    factor: TextRange,
    left: TextRange,
    right: TextRange,
    left_text: String,
    right_text: String,
    comma_gap: String,
    has_integer_one: bool,
    msrv: crate::written_msrv::Msrv,
    require_unsigned: bool,
}

impl Site {
    #[must_use]
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        let operator = binary.op_kind()?;
        let left = strip(binary.lhs()?)?;
        let right = strip(binary.rhs()?)?;
        let (addition, factor, require_unsigned) = match operator {
            BinaryOp::ArithOp(ArithOp::Div)
                if integer_literal(&right, 2) || float_literal(&right, 2.0) =>
            {
                (left, right.syntax().text_range(), false)
            },
            BinaryOp::ArithOp(ArithOp::Mul) if float_literal(&left, 0.5) => {
                (right, left.syntax().text_range(), false)
            },
            BinaryOp::ArithOp(ArithOp::Mul) if float_literal(&right, 0.5) => {
                (left, right.syntax().text_range(), false)
            },
            BinaryOp::ArithOp(ArithOp::Shr) if integer_literal(&right, 1) => {
                (left, right.syntax().text_range(), true)
            },
            _ => return None,
        };
        let Expr::BinExpr(add) = addition else {
            return None;
        };
        if add.op_kind()? != BinaryOp::ArithOp(ArithOp::Add) {
            return None;
        }
        let left_operand = strip(add.lhs()?)?;
        let right_operand = strip(add.rhs()?)?;
        if is_add(&left_operand) || is_add(&right_operand) {
            return None;
        }
        // Type queries use stripped expressions. Edits need the original delimiters.
        let written_left = add.lhs()?;
        let written_right = add.rhs()?;
        let operator_range = add.op_token()?.text_range();
        let expression_start = usize::from(add.syntax().text_range().start());
        let expression = add.syntax().text().to_string();
        let before_start = usize::from(written_left.syntax().text_range().end())
            - usize::from(add.syntax().text_range().start());
        let operator_start = usize::from(operator_range.start()) - expression_start;
        let operator_end = usize::from(operator_range.end()) - expression_start;
        let right_start =
            usize::from(written_right.syntax().text_range().start()) - expression_start;
        let before = expression.get(before_start..operator_start)?;
        let after = expression.get(operator_end..right_start)?;
        let preserved_before = if before.contains("//") || before.contains("/*") {
            before
        } else {
            ""
        };
        let preserved_after = if after.trim().is_empty() { " " } else { after };
        let comma_gap = format!("{preserved_before},{preserved_after}");
        Some(Self {
            range: location(binary.syntax()),
            factor,
            left: left_operand.syntax().text_range(),
            right: right_operand.syntax().text_range(),
            left_text: written_left.syntax().text().to_string(),
            right_text: written_right.syntax().text().to_string(),
            comma_gap,
            has_integer_one: integer_literal(&left_operand, 1)
                || integer_literal(&right_operand, 1),
            msrv: crate::written_msrv::inherited(binary.syntax())?,
            require_unsigned,
        })
    }

    /// Apply Clippy's effective minimum supported Rust version.
    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        self.meets_msrv((1, 85), configured, manifest)
    }

    fn meets_msrv(
        &self,
        minimum: (u32, u32),
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> bool {
        match self.msrv {
            crate::written_msrv::Msrv::Explicit(major, minor) => (major, minor) >= minimum,
            crate::written_msrv::Msrv::Unspecified => match configured {
                Some(text) => crate::written_msrv::parse(text).is_some_and(|v| v >= minimum),
                None => manifest.is_none_or(|v| v >= (u64::from(minimum.0), u64::from(minimum.1))),
            },
        }
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![
            crate::ask(self.left, Want::Type),
            crate::ask(self.right, Want::Type),
        ];
        if !self.require_unsigned {
            asks.push(crate::ask(self.factor, Want::Type));
        }
        asks
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        let left = facts.type_of(crate::ask(self.left, Want::Type).span)?;
        let right = facts.type_of(crate::ask(self.right, Want::Type).span)?;
        if left != right {
            return None;
        }
        if !self.require_unsigned
            && facts.type_of(crate::ask(self.factor, Want::Type).span)? != left
        {
            return None;
        }
        let minimum = match left {
            Type::Integer(name) if !self.require_unsigned && primitive_integer(name) => {
                if name.starts_with('i') {
                    (1, 87)
                } else {
                    (1, 85)
                }
            },
            Type::Integer(name) if self.require_unsigned && unsigned_integer(name) => (1, 85),
            Type::Float(name)
                if !self.require_unsigned && matches!(name.as_str(), "f32" | "f64") =>
            {
                (1, 85)
            },
            _ => return None,
        };
        if !self.meets_msrv(minimum, configured, manifest) {
            return None;
        }
        if matches!(left, Type::Integer(_)) && self.has_integer_one {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of `midpoint` which can overflow",
        })
    }

    pub fn edit(&self, facts: &Facts) -> Option<crate::SourceEdit> {
        let ty = facts.type_of(crate::ask(self.left, Want::Type).span)?;
        let name = match ty {
            Type::Integer(name) if primitive_integer(name) => name,
            Type::Float(name) if matches!(name.as_str(), "f32" | "f64") => name,
            _ => return None,
        };
        Some(crate::SourceEdit {
            range: self.range,
            replacement: format!(
                "{name}::midpoint({}{}{})",
                self.left_text, self.comma_gap, self.right_text
            ),
        })
    }
}

fn primitive_integer(name: &str) -> bool {
    matches!(
        name,
        "i8" | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
    )
}

fn unsigned_integer(name: &str) -> bool {
    matches!(name, "u8" | "u16" | "u32" | "u64" | "u128" | "usize")
}

fn integer_literal(expr: &Expr, expected: u128) -> bool {
    let Expr::Literal(literal) = expr else {
        return false;
    };
    matches!(literal.kind(), LiteralKind::IntNumber(number) if matches!(number.value(), Ok(value) if value == expected))
}

fn is_add(expr: &Expr) -> bool {
    matches!(expr, Expr::BinExpr(binary) if binary.op_kind() == Some(BinaryOp::ArithOp(ArithOp::Add)))
}

fn float_literal(expr: &Expr, expected: f64) -> bool {
    let Expr::Literal(literal) = expr else {
        return false;
    };
    let LiteralKind::FloatNumber(number) = literal.kind() else {
        return false;
    };
    let (text, _) = number.split_into_parts();
    matches!(
        text.replace('_', "").parse::<f64>(),
        Ok(value) if value == expected
    )
}

#[cfg(test)]
#[path = "tests/manual_midpoint.rs"]
mod tests;
