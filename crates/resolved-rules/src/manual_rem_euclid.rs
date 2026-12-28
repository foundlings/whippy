use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, Expr, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::{in_const_function, location};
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
    #[must_use]
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        if !crate::written_msrv::supports_at(binary.syntax(), (1, 38))
            || (in_const_function(binary.syntax())
                && !crate::written_msrv::supports_at(binary.syntax(), (1, 52)))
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
        let Expr::BinExpr(rem) = inner_rem else {
            return None;
        };
        if rem.op_kind()? != BinaryOp::ArithOp(ArithOp::Rem) {
            return None;
        }
        let inner_value = strip(rem.lhs()?)?;
        let inner_divisor = strip(rem.rhs()?)?;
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

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        [self.value, self.divisor]
            .into_iter()
            .map(|range| crate::ask(range, Want::Type))
            .collect()
    }

    #[must_use]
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
    let Expr::PathExpr(path) = expr else {
        return false;
    };
    let Some(identifier) = path.path().and_then(|path| path.as_single_name_ref()) else {
        return false;
    };
    let name = identifier.text();
    let node = expr.syntax();
    let has_type =
        |ty: Option<ast::Type>| ty.is_some_and(|ty| !matches!(ty, ast::Type::InferType(_)));
    let binding = |pat: ast::Pat| matches!(pat, ast::Pat::IdentPat(pat) if pat.name().is_some_and(|id| id.text() == name));
    for parent in node.ancestors() {
        if let Some(block) = ast::StmtList::cast(parent.clone())
            && let Some(local) = block
                .statements()
                .take_while(|statement| {
                    statement.syntax().text_range().end() <= node.text_range().start()
                })
                .filter_map(|statement| ast::LetStmt::cast(statement.syntax().clone()))
                .filter(|local| local.pat().is_some_and(binding))
                .last()
        {
            return has_type(local.ty());
        }
        if let Some(function) = ast::Fn::cast(parent) {
            return function.param_list().is_some_and(|parameters| {
                parameters.params().any(|parameter| {
                    parameter.pat().is_some_and(binding) && has_type(parameter.ty())
                })
            });
        }
    }
    false
}

#[cfg(test)]
#[path = "tests/manual_rem_euclid.rs"]
mod tests;
