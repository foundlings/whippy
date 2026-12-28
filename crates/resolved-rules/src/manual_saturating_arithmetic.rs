use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasArgList, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::location;
use crate::operator_value::literal_integer;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_saturating_arithmetic",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    value: TextRange,
    amount: TextRange,
    fallback: TextRange,
    method: String,
    fallback_method: String,
    fallback_spelling: String,
}

impl Site {
    pub fn lower(call: &ast::MethodCallExpr, node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let fallback_method = call.name_ref()?.text().to_string();
        if !matches!(fallback_method.as_str(), "unwrap_or" | "unwrap_or_default") {
            return None;
        }
        let mut args = call.arg_list()?.args();
        let fallback = if fallback_method == "unwrap_or" {
            args.next()?
        } else {
            return None;
        };
        if args.next().is_some() {
            return None;
        }
        let Expr::MethodCallExpr(operation) = call.receiver()? else {
            return None;
        };
        let method = operation.name_ref()?.text().to_string();
        if !matches!(
            method.as_str(),
            "checked_add" | "checked_sub" | "checked_mul"
        ) || operation.arg_list()?.args().count() != 1
        {
            return None;
        }
        let amount = operation.arg_list()?.args().next()?;
        let spelling = fallback.syntax().text().to_string();
        if matches!(method.as_str(), "checked_add" | "checked_mul")
            && (literal_integer(fallback.clone()).is_some_and(|(value, _)| value == 0)
                || (spelling.starts_with('u')
                    && (spelling.ends_with("::MIN") || spelling.ends_with("::min_value()"))))
        {
            return None;
        }
        Some(Self {
            range: location(node),
            value: operation.receiver()?.syntax().text_range(),
            amount: amount.syntax().text_range(),
            fallback: fallback.syntax().text_range(),
            method,
            fallback_method,
            fallback_spelling: spelling,
        })
    }

    pub fn asks(&self) -> Vec<Ask> {
        [self.value, self.amount, self.fallback]
            .into_iter()
            .map(|range| crate::ask(range, Want::Type))
            .chain([
                crate::ask(self.amount, Want::DirectConstant),
                crate::ask(self.fallback, Want::DirectConstant),
            ])
            .collect()
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Type::Integer(name) = facts.type_of(crate::ask(self.value, Want::Type).span)? else {
            return None;
        };
        if facts.type_of(crate::ask(self.fallback, Want::Type).span)?
            != facts.type_of(crate::ask(self.value, Want::Type).span)?
        {
            return None;
        }
        let upper_spelling = format!("{name}::MAX");
        let upper_function = format!("{name}::max_value()");
        let lower_spelling = format!("{name}::MIN");
        let lower_function = format!("{name}::min_value()");
        let upper = self.fallback_spelling == upper_spelling
            || self.fallback_spelling == upper_function
            || numeric_boundary(facts, self.fallback, name, true);
        let lower = self.fallback_spelling == lower_spelling
            || self.fallback_spelling == lower_function
            || numeric_boundary(facts, self.fallback, name, false);
        let signed_amount = match facts.answer(
            crate::ask(self.amount, Want::DirectConstant).span,
            Want::DirectConstant,
        ) {
            Some(Answer::Constant(Constant::Integer(value))) => Some(*value),
            _ => None,
        };
        let suitable = if name.starts_with('u') {
            match (self.method.as_str(), lower, upper) {
                ("checked_add" | "checked_mul", _, true) | ("checked_sub", true, _) => true,
                _ => false,
            }
        } else {
            match (self.method.as_str(), signed_amount, upper, lower) {
                ("checked_add", Some(value), true, _) if value > 0 => true,
                ("checked_add", Some(value), _, true) if value < 0 => true,
                ("checked_sub", Some(value), _, true) if value > 0 => true,
                ("checked_sub", Some(value), true, _) if value < 0 => true,
                _ => false,
            }
        };
        (suitable && self.fallback_method == "unwrap_or").then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual saturating arithmetic",
        })
    }
}

fn numeric_boundary(facts: &Facts, range: TextRange, name: &str, maximum: bool) -> bool {
    let Some(Answer::Constant(Constant::Integer(value))) = facts.answer(
        crate::ask(range, Want::DirectConstant).span,
        Want::DirectConstant,
    ) else {
        return false;
    };
    match (name, maximum) {
        ("u8", true) => *value == i128::from(u8::MAX),
        ("u16", true) => *value == i128::from(u16::MAX),
        ("u32", true) => i128::try_from(u32::MAX).is_ok_and(|max| *value == max),
        ("u64", true) => i128::try_from(u64::MAX).is_ok_and(|max| *value == max),
        ("u8" | "u16" | "u32" | "u64" | "u128" | "usize", false) => *value == 0,
        ("i8", true) => *value == i128::from(i8::MAX),
        ("i16", true) => *value == i128::from(i16::MAX),
        ("i32", true) => *value == i128::from(i32::MAX),
        ("i64", true) => *value == i128::from(i64::MAX),
        ("i8", false) => *value == i128::from(i8::MIN),
        ("i16", false) => *value == i128::from(i16::MIN),
        ("i32", false) => *value == i128::from(i32::MIN),
        ("i64", false) => *value == i128::from(i64::MIN),
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/manual_saturating_arithmetic.rs"]
mod tests;
