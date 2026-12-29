use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, BinaryOp, CmpOp, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::{in_const_function, location};
use crate::operator_value::{literal_integer, strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_is_multiple_of",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    value: TextRange,
    divisor: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        if !crate::written_msrv::supports_at(binary.syntax(), (1, 87))
            || in_const_function(binary.syntax())
        {
            return None;
        }
        let BinaryOp::CmpOp(op) = binary.op_kind()? else {
            return None;
        };
        let left = strip(binary.lhs()?)?;
        let right = strip(binary.rhs()?)?;
        let zero = |expr: &Expr| literal_integer(expr.clone()).is_some_and(|(n, _)| n == 0);
        let remainder = if zero(&right)
            && matches!(
                op,
                CmpOp::Eq { .. }
                    | CmpOp::Ord {
                        ordering: ast::Ordering::Greater,
                        strict: true
                    }
            ) {
            left
        } else if zero(&left)
            && matches!(
                op,
                CmpOp::Eq { .. }
                    | CmpOp::Ord {
                        ordering: ast::Ordering::Less,
                        strict: true
                    }
            )
        {
            right
        } else {
            return None;
        };
        let Expr::BinExpr(rem) = remainder else {
            return None;
        };
        if rem.op_kind()? != BinaryOp::ArithOp(ast::ArithOp::Rem) {
            return None;
        }
        let value = strip(rem.lhs()?)?;
        let divisor = strip(rem.rhs()?)?;
        if !certain_closure_operand(&value) {
            return None;
        }
        if literal_integer(divisor.clone()).is_some_and(|(n, _)| n == 0) {
            return None;
        }
        Some(Self {
            range: location(binary.syntax()),
            value: value.syntax().text_range(),
            divisor: divisor.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        [self.value, self.divisor]
            .into_iter()
            .map(|range| crate::ask(range, Want::Type))
            .collect()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let integer = |range| {
            let mut ty = facts.type_of(crate::ask(range, Want::Type).span)?;
            while let Type::Reference(inner) = ty {
                ty = inner.as_ref();
            }
            let Type::Integer(name) = ty else {
                return None;
            };
            Some(name)
        };
        let ty = integer(self.value)?;
        if !ty.starts_with('u') || integer(self.divisor)? != ty {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of `.is_multiple_of()`",
        })
    }
}

fn certain_closure_operand(expr: &Expr) -> bool {
    let Expr::PathExpr(path) = expr else {
        return true;
    };
    let Some(name) = path
        .path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
    else {
        return false;
    };
    for closure in expr.syntax().ancestors().filter_map(ast::ClosureExpr::cast) {
        let Some(parameters) = closure.param_list() else {
            return false;
        };
        if let Some(parameter) = parameters.params().find(|parameter| {
            parameter
                .pat()
                .is_some_and(|pattern| pattern.syntax().text() == name.text())
        }) {
            return parameter
                .ty()
                .is_some_and(|ty| !matches!(ty, ast::Type::InferType(_)));
        }
    }
    true
}

#[cfg(test)]
#[path = "tests/manual_is_multiple_of.rs"]
mod tests;
