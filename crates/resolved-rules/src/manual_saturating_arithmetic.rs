use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasArgList, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Definition, Facts, Owner, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::location;
use crate::operator_value::{Extreme, IntegerType, Value, literal_integer};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_saturating_arithmetic",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    value: TextRange,
    method_range: TextRange,
    amount: TextRange,
    fallback: Option<TextRange>,
    fallback_value: Option<Value>,
    method: String,
    fallback_method: String,
    fallback_spelling: String,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr, node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let fallback_method = call.name_ref()?.text().to_string();
        if !matches!(fallback_method.as_str(), "unwrap_or" | "unwrap_or_default") {
            return None;
        }
        let mut args = call.arg_list()?.args();
        let fallback = if fallback_method == "unwrap_or" {
            Some(args.next()?)
        } else {
            None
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
        let fallback_value = fallback.as_ref().and_then(Value::local);
        let spelling = fallback
            .as_ref()
            .map_or_else(String::new, |value| value.syntax().text().to_string());
        if fallback_method == "unwrap_or_default" && !matches!(method.as_str(), "checked_sub") {
            return None;
        }
        if fallback_method == "unwrap_or"
            && matches!(method.as_str(), "checked_add" | "checked_mul")
            && (fallback.as_ref().is_some_and(|value| {
                literal_integer(value.clone()).is_some_and(|(number, _)| number == 0)
            }) || (spelling.starts_with('u')
                && (spelling.ends_with("::MIN") || spelling.ends_with("::min_value()"))))
        {
            return None;
        }
        Some(Self {
            range: location(node),
            value: operation.receiver()?.syntax().text_range(),
            method_range: operation.syntax().text_range(),
            amount: amount.syntax().text_range(),
            fallback: fallback.map(|value| value.syntax().text_range()),
            fallback_value,
            method,
            fallback_method,
            fallback_spelling: spelling,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        [Some(self.value), Some(self.amount), self.fallback]
            .into_iter()
            .flatten()
            .map(|range| crate::ask(range, Want::Type))
            .chain([crate::ask(self.amount, Want::DirectConstant)])
            .chain(
                self.fallback
                    .map(|range| crate::ask(range, Want::DirectConstant)),
            )
            .chain(self.fallback_value.as_ref().into_iter().flat_map(|value| {
                let mut asks = Vec::new();
                value.asks(&mut asks);
                asks
            }))
            .chain([crate::ask(self.method_range, Want::Definition)])
            .collect()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let value_type = facts.type_of(crate::ask(self.value, Want::Type).span)?;
        let Type::Integer(name) = value_type else {
            return None;
        };
        if self.fallback.is_some_and(|fallback| {
            facts.type_of(crate::ask(fallback, Want::Type).span) != Some(value_type)
        }) {
            return None;
        }
        if !matches!(
            facts.definition(crate::ask(self.method_range, Want::Definition).span),
            Some(Definition::Method {
                // Primitive integer receivers have inherent methods without an ADT.
                owner: Owner::NonAdt,
                name,
            }) if name == &self.method
        ) {
            return None;
        }
        let upper_spelling = format!("{name}::MAX");
        let upper_function = format!("{name}::max_value()");
        let lower_spelling = format!("{name}::MIN");
        let lower_function = format!("{name}::min_value()");
        let integer_type = IntegerType::from_type(value_type);
        let fallback_extreme = integer_type.and_then(|ty| {
            self.fallback_value
                .as_ref()
                .and_then(|value| value.extreme(ty, facts))
        });
        let upper = self.fallback_spelling == upper_spelling
            || self.fallback_spelling == upper_function
            || self
                .fallback
                .is_some_and(|range| numeric_boundary(facts, range, name, true))
            || fallback_extreme == Some(Extreme::Maximum);
        let lower = self.fallback_spelling == lower_spelling
            || self.fallback_spelling == lower_function
            || self
                .fallback
                .is_some_and(|range| numeric_boundary(facts, range, name, false))
            || fallback_extreme == Some(Extreme::Minimum)
            || (self.fallback_method == "unwrap_or_default" && name.starts_with('u'));
        let signed_amount = match facts.answer(
            crate::ask(self.amount, Want::DirectConstant).span,
            Want::DirectConstant,
        ) {
            Some(Answer::Constant(Constant::Integer(value))) => Some(*value),
            _ => None,
        };
        let suitable = if name.starts_with('u') {
            matches!(
                (self.method.as_str(), lower, upper),
                ("checked_add" | "checked_mul", _, true) | ("checked_sub", true, _)
            )
        } else {
            match (self.method.as_str(), signed_amount, upper, lower) {
                ("checked_add", Some(value), true, _) if value > 0 => true,
                ("checked_add", Some(value), _, true) if value < 0 => true,
                ("checked_sub", Some(value), _, true) if value > 0 => true,
                ("checked_sub", Some(value), true, _) if value < 0 => true,
                _ => false,
            }
        };
        (suitable
            && matches!(
                self.fallback_method.as_str(),
                "unwrap_or" | "unwrap_or_default"
            ))
        .then_some(Candidate {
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
        ("u32", true) => *value == i128::from(u32::MAX),
        ("u64", true) => *value == i128::from(u64::MAX),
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
