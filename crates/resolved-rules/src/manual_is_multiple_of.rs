use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, BinaryOp, CmpOp, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::{in_const_function, location, msrv_at_least};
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
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        if !msrv_at_least(binary.syntax(), (1, 87)) || in_const_function(binary.syntax()) {
            return None;
        }
        let op = match binary.op_kind()? {
            BinaryOp::CmpOp(op) => op,
            _ => return None,
        };
        let left = strip(binary.lhs()?)?;
        let right = strip(binary.rhs()?)?;
        let zero = |expr: &Expr| literal_integer(expr.clone()).is_some_and(|(n, _)| n == 0);
        let remainder = match op {
            CmpOp::Eq { .. } if zero(&right) => left,
            CmpOp::Eq { .. } if zero(&left) => right,
            CmpOp::Ord {
                ordering: ast::Ordering::Greater,
                strict: true,
            } if zero(&right) => left,
            CmpOp::Ord {
                ordering: ast::Ordering::Less,
                strict: true,
            } if zero(&left) => right,
            _ => return None,
        };
        let Expr::BinExpr(rem) = remainder.clone() else {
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

    pub fn asks(&self) -> Vec<Ask> {
        [self.value, self.divisor]
            .into_iter()
            .map(|range| crate::ask(range, Want::Type))
            .collect()
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let integer = |range| {
            let mut ty = facts.type_of(crate::ask(range, Want::Type).span)?;
            while let Type::Reference(inner) = ty { ty = inner.as_ref(); }
            match ty { Type::Integer(name) => Some(name), _ => None }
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
    let Some(closure) = expr.syntax().ancestors().find_map(ast::ClosureExpr::cast) else {
        return true;
    };
    let Expr::PathExpr(path) = expr else { return true };
    let Some(name) = path.path().and_then(|path| path.segment()).and_then(|segment| segment.name_ref()) else {
        return false;
    };
    let Some(parameters) = closure.param_list() else { return true };
    let Some(parameter) = parameters.params().find(|parameter| {
        parameter.pat().is_some_and(|pattern| pattern.syntax().text().to_string() == name.text())
    }) else {
        return true;
    };
    parameter.ty().is_some_and(|ty| !matches!(ty, ast::Type::InferType(_)))
}

#[cfg(test)]
#[path = "tests/manual_is_multiple_of.rs"]
mod tests;
