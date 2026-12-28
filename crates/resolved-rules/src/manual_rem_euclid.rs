use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::{in_const_function, location, msrv_at_least};
use crate::operator_value::{literal_integer, strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_rem_euclid",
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
        if !msrv_at_least(binary.syntax(), (1, 38))
            || (in_const_function(binary.syntax()) && !msrv_at_least(binary.syntax(), (1, 52)))
        {
            return None;
        }
        if binary.op_kind()? != BinaryOp::ArithOp(ArithOp::Rem) {
            return None;
        }
        let outer_divisor = strip(binary.rhs()?)?;
        let (outer_value, outer_suffix) = literal_integer(outer_divisor.clone())?;
        if outer_value == 0 {
            return None;
        }
        let Expr::BinExpr(add) = strip(binary.lhs()?)? else {
            return None;
        };
        if add.op_kind()? != BinaryOp::ArithOp(ArithOp::Add) {
            return None;
        }
        let left = strip(add.lhs()?)?;
        let right = strip(add.rhs()?)?;
        let (inner_rem, inner_const) = if literal_integer(left.clone()).is_some() {
            (right, left)
        } else {
            (left, right)
        };
        let (inner_value, inner_divisor) = match inner_rem {
            Expr::BinExpr(rem) if rem.op_kind() == Some(BinaryOp::ArithOp(ArithOp::Rem)) => {
                (strip(rem.lhs()?)?, strip(rem.rhs()?)?)
            },
            _ => return None,
        };
        if literal_integer(inner_divisor.clone())
            .is_none_or(|(n, suffix)| n != outer_value || suffix != outer_suffix)
            || literal_integer(inner_const)
                .is_none_or(|(n, suffix)| n != outer_value || suffix != outer_suffix)
        {
            return None;
        }
        if !has_declared_integer(&inner_value) {
            return None;
        }
        Some(Self {
            range: location(binary.syntax()),
            value: inner_value.syntax().text_range(),
            divisor: outer_divisor.syntax().text_range(),
        })
    }

    pub fn asks(&self) -> Vec<Ask> {
        [self.value, self.divisor]
            .into_iter()
            .map(|range| crate::ask(range, Want::Type))
            .collect()
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let value = facts.type_of(crate::ask(self.value, Want::Type).span)?;
        let divisor = facts.type_of(crate::ask(self.divisor, Want::Type).span)?;
        if value != divisor || !matches!(value, Type::Integer(_)) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual `rem_euclid` implementation",
        })
    }
}

fn has_declared_integer(expr: &Expr) -> bool {
    let Some(name) = (match expr {
        Expr::PathExpr(path) => path.path()?.segment()?.name_ref()?.text().to_string(),
        _ => return false,
    }) else {
        return false;
    };
    let node = expr.syntax();
    for block in node.ancestors().filter_map(ast::BlockExpr::cast) {
        if let Some(statements) = block.stmt_list()
            && statements.statements().any(|statement| {
                let ast::Stmt::LetStmt(local) = statement else { return false };
                local.pat().is_some_and(|pattern| pattern.syntax().text().to_string() == name)
                    && local.ty().is_some_and(|ty| !matches!(ty, ast::Type::InferType(_)))
            })
        {
            return true;
        }
    }
    let Some(function) = node.ancestors().find_map(ast::Fn::cast) else { return false };
    function.param_list().is_some_and(|parameters| {
        parameters.params().any(|parameter| {
            parameter.pat().is_some_and(|pattern| pattern.syntax().text().to_string() == name)
                && parameter.ty().is_some_and(|ty| !matches!(ty, ast::Type::InferType(_)))
        })
    })
}

#[cfg(test)]
#[path = "tests/manual_rem_euclid.rs"]
mod tests;
