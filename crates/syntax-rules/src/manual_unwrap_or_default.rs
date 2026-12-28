//! Replace a direct zero fallback match with `Option::unwrap_or_default`.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Origin, StandardVariant, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_unwrap_or_default",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    some: Ask,
    none: Ask,
    default: Option<Ask>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if crate::constant_context::contains(node) {
            return None;
        }
        let matching = ast::MatchExpr::cast(node.clone())?;
        let (first, second) = support::two_arms(&matching)?;
        let first_pattern = first.pat()?;
        let second_pattern = second.pat()?;
        let first_body = support::plain_expr(first.expr()?)?;
        let second_body = support::plain_expr(second.expr()?)?;
        let (some_pattern, some_body, none_pattern, none_body) =
            if support::is_variant_name(&first_pattern, "Some")
                && support::is_variant_name(&second_pattern, "None")
            {
                (first_pattern, first_body, second_pattern, second_body)
            } else if support::is_variant_name(&second_pattern, "Some")
                && support::is_variant_name(&first_pattern, "None")
            {
                (second_pattern, second_body, first_pattern, first_body)
            } else {
                return None;
            };
        let (name, some) = support::unwrapped_binding(&some_pattern, "Some")?;
        if !support::same_written_name(&some_body, &name) {
            return None;
        }
        let default = default_fallback(&none_body);
        if !support::simple_default_literal(&none_body) && default.is_none() {
            return None;
        }
        Some(Self {
            range: support::match_range(&matching)?,
            some,
            none: support::variant(&none_pattern, StandardVariant::OptionNone),
            default,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [Some(self.some), Some(self.none), self.default]
            .into_iter()
            .flatten()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if ![self.some, self.none]
            .into_iter()
            .all(|ask| holds(facts, ask))
            || self.default.is_some_and(|ask| !default_type(facts, ask))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this pattern can be simplified with `Option::unwrap_or_default`",
        })
    }
}

fn default_fallback(expression: &ast::Expr) -> Option<Ask> {
    let ast::Expr::CallExpr(call) = expression else {
        return None;
    };
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    let name_token = callee.path()?.segment()?.name_ref()?;
    let name = name_token.text();
    let qualifier = callee.path()?.qualifier()?.syntax().text().to_string();
    matches!(
        (name, qualifier.as_str()),
        (
            "default",
            "Vec" | "String" | "std::vec::Vec" | "std::string::String"
        ) | (
            "new",
            "Vec" | "String" | "std::vec::Vec" | "std::string::String"
        )
    )
    .then(|| crate::pattern_sites::ask(expression, Want::Type))
}

fn default_type(facts: &Facts, ask: Ask) -> bool {
    matches!(
        facts.answer(ask.span, ask.want),
        Some(Answer::Type(Type::Adt {
            origin: Origin::Builtin,
            path,
            ..
        })) if matches!(path.as_str(), "vec::Vec" | "string::String")
    )
}

#[cfg(test)]
#[path = "tests/manual_unwrap_or_default.rs"]
mod tests;
