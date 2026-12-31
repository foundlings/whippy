//! Direct projections from an owned or borrowed Result into an Option.
use crate::{
    maybe_flow_support as support,
    pattern_sites::{ask, holds, unparenthesized},
};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, StandardVariant, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_ok_err",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    projection: Projection,
    questions: Vec<Ask>,
    input_type: Ask,
}

#[derive(Clone, Copy)]
enum Projection {
    Ok,
    Err,
}

enum Fallback {
    Opposite(Ask),
    Wildcard,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expr = ast::Expr::cast(node.clone())?;
        if crate::constant_context::contains(node) {
            return None;
        }
        if let ast::Expr::MatchExpr(matching) = expr {
            let (first, second) = support::two_arms(&matching)?;
            let range = support::match_range(&matching)?;
            let input = ask(&matching.expr()?, Want::Type);
            for (arm, other, first_arm) in [(&first, &second, true), (&second, &first, false)] {
                let Some(mut site) =
                    Self::projection(range, input, arm.pat()?, arm.expr()?, other.expr()?)
                else {
                    continue;
                };
                if let Fallback::Opposite(question) =
                    fallback_variant(&other.pat()?, site.projection, first_arm)?
                {
                    site.questions.push(question);
                }
                return Some(site);
            }
            return None;
        }
        let branch = support::Branch::lower(&expr)?;
        Self::projection(
            branch.range,
            ask(&branch.input, Want::Type),
            branch.pattern,
            branch.success,
            branch.failure,
        )
    }

    fn projection(
        range: TextRange,
        input_type: Ask,
        pattern: ast::Pat,
        success: ast::Expr,
        failure: ast::Expr,
    ) -> Option<Self> {
        let pattern = unparenthesized(pattern)?;
        let projection = if support::is_variant_name(&pattern, "Ok") {
            Projection::Ok
        } else if support::is_variant_name(&pattern, "Err") {
            Projection::Err
        } else {
            return None;
        };
        let ast::Pat::TupleStructPat(tuple) = &pattern else {
            return None;
        };
        let field = unparenthesized(crate::pattern_sites::tuple_field(tuple)?)?;
        if matches!(field, ast::Pat::IdentPat(binding) if binding.mut_token().is_some()) {
            return None;
        }
        let (name, variant) = support::unwrapped_binding(&pattern, projection.name())?;
        let success = support::plain_expr(success)?;
        let failure = support::plain_expr(failure)?;
        let mapped = support::plain_expr(support::constructor_argument(&success, "Some")?)?;
        let ast::Expr::PathExpr(path) = &mapped else {
            return None;
        };
        if path.path()?.as_single_name_ref()?.text() != name.as_str() {
            return None;
        }
        Some(Self {
            range,
            projection,
            input_type,
            questions: vec![
                variant,
                support::constructor_ask(&success, "Some")?,
                support::unit_variant_ask(&failure, "None")?,
                // Reborrowing can adjust the expression without changing the Option payload.
                ask(
                    &mapped,
                    Want::UnadjustedOrSamePayload(crate::pattern_sites::span(range)),
                ),
            ],
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.questions.iter().copied().chain([self.input_type])
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let mut input = facts.type_of(self.input_type.span)?;
        while let Type::Reference(inner) = input {
            input = inner;
        }
        if !self
            .questions
            .iter()
            .all(|question| holds(facts, *question))
            || !matches!(input, Type::Adt {
                origin: Origin::Builtin, path, ..
            } if path == "result::Result")
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.projection {
                Projection::Ok => "manual implementation of `ok`",
                Projection::Err => "manual implementation of `err`",
            },
        })
    }
}

impl Projection {
    fn name(self) -> &'static str {
        match self {
            Self::Ok => "Ok",
            Self::Err => "Err",
        }
    }
}

fn fallback_variant(
    pattern: &ast::Pat,
    projected: Projection,
    wildcard_allowed: bool,
) -> Option<Fallback> {
    let pattern = unparenthesized(pattern.clone())?;
    let opposite = match projected {
        Projection::Ok => ("Err", StandardVariant::ResultErr),
        Projection::Err => ("Ok", StandardVariant::ResultOk),
    };
    if support::is_variant_name(&pattern, opposite.0) {
        let ask = support::single_variant(&pattern, opposite.0, opposite.1)?;
        let ast::Pat::TupleStructPat(tuple) = pattern else {
            return None;
        };
        let field = crate::pattern_sites::tuple_field(&tuple)?;
        return wildcard_or_binding(&field).then_some(Fallback::Opposite(ask));
    }
    (wildcard_allowed && wildcard_or_binding(&pattern)).then_some(Fallback::Wildcard)
}

fn wildcard_or_binding(pattern: &ast::Pat) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only unguarded bindings and wildcards discard any payload"
    )]
    match pattern {
        ast::Pat::WildcardPat(_) => true,
        ast::Pat::IdentPat(binding) if binding.pat().is_none() => true,
        ast::Pat::IdentPat(binding) if binding.pat().is_some() => binding
            .pat()
            .and_then(unparenthesized)
            .is_some_and(|inner| matches!(inner, ast::Pat::WildcardPat(_))),
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/manual_ok_err.rs"]
mod tests;
