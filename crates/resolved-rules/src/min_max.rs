use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_value::literal_integer;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::min_max",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

pub struct Site {
    pub range: TextRange,
    outer: TextRange,
    inner: TextRange,
    outer_value: TextRange,
    inner_value: TextRange,
    outer_method: String,
}

fn argument(call: &ast::MethodCallExpr) -> Option<ast::Expr> {
    let mut args = call.arg_list()?.args();
    let value = args.next()?;
    args.next().is_none().then_some(value)
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr, node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let receiver = call.receiver()?;
        let ast::Expr::MethodCallExpr(inner) = receiver else {
            return None;
        };
        let outer_method = call.name_ref()?.text().to_string();
        let inner_method = inner.name_ref()?.text().to_string();
        if !matches!(
            (outer_method.as_str(), inner_method.as_str()),
            ("min", "max") | ("max", "min")
        ) {
            return None;
        }
        let outer_value = argument(call)?;
        let inner_value = argument(&inner)?;
        if let (Some((outer, _)), Some((inside, _))) = (
            literal_integer(outer_value.clone()),
            literal_integer(inner_value.clone()),
        ) {
            let constant_result = match outer_method.as_str() {
                "min" => outer <= inside,
                "max" => outer >= inside,
                _ => false,
            };
            if !constant_result {
                return None;
            }
        }
        Some(Self {
            range: crate::operator_site::location(node),
            outer: call.syntax().text_range(),
            inner: inner.syntax().text_range(),
            outer_value: outer_value.syntax().text_range(),
            inner_value: inner_value.syntax().text_range(),
            outer_method,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        vec![
            crate::ask(self.outer, Want::OrdMinMax),
            crate::ask(self.inner, Want::OrdMinMax),
            crate::ask(self.outer_value, Want::Type),
            crate::ask(self.inner_value, Want::Type),
            crate::ask(self.outer_value, Want::DirectConstant),
            crate::ask(self.inner_value, Want::DirectConstant),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !facts.holds(
            crate::ask(self.outer, Want::OrdMinMax).span,
            Want::OrdMinMax,
        ) || !facts.holds(
            crate::ask(self.inner, Want::OrdMinMax).span,
            Want::OrdMinMax,
        ) {
            return None;
        }
        let ty = facts.type_of(crate::ask(self.outer_value, Want::Type).span)?;
        if facts.type_of(crate::ask(self.inner_value, Want::Type).span)? != ty {
            return None;
        }
        let Type::Integer(_) = ty else { return None };
        let value = |range| {
            let Answer::Constant(Constant::Integer(value)) = facts.answer(
                crate::ask(range, Want::DirectConstant).span,
                Want::DirectConstant,
            )?
            else {
                return None;
            };
            Some(*value)
        };
        let outer = value(self.outer_value)?;
        let inner = value(self.inner_value)?;
        let constant = matches!(
            (self.outer_method.as_str(), outer.cmp(&inner)),
            ("min", std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
                | (
                    "max",
                    std::cmp::Ordering::Greater | std::cmp::Ordering::Equal
                )
        );
        constant.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this `min`/`max` combination leads to a constant result",
        })
    }
}

#[cfg(test)]
#[path = "tests/min_max.rs"]
mod tests;
