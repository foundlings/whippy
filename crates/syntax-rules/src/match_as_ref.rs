//! Recognize an Option match that only borrows and forwards its payload.
use crate::pattern_sites::{
    ask, complete_arms, conditional, holds, match_range, plain_block_value, tuple_field,
    unparenthesized, variant_pattern_name,
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, StandardVariant, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_as_ref",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct BorrowMatch {
    pub range: TextRange,
    questions: [Ask; 6],
    borrow: Borrow,
}

enum Borrow {
    Shared,
    Mutable,
}

impl BorrowMatch {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let matching = ast::MatchExpr::cast(node.clone())?;
        let mut arms = complete_arms(&matching)?.arms();
        let first = arms.next()?;
        let second = arms.next()?;
        if arms.next().is_some()
            || [&first, &second]
                .into_iter()
                .any(|arm| conditional(arm) || arm.guard().is_some())
        {
            return None;
        }
        let first_pat = unparenthesized(first.pat()?)?;
        let (some, none) = if variant_pattern_name(&first_pat).as_deref() == Some("None") {
            (second, first)
        } else {
            (first, second)
        };
        let some_pattern = unparenthesized(some.pat()?)?;
        let ast::Pat::TupleStructPat(tuple) = &some_pattern else {
            return None;
        };
        let ast::Pat::IdentPat(binding) = unparenthesized(tuple_field(tuple)?)? else {
            return None;
        };
        binding.ref_token()?;
        let name = binding.name()?;

        let ast::Expr::CallExpr(forward) = plain_block_value(some.expr()?)? else {
            return None;
        };
        let callee = forward.expr()?;
        let mut args = forward.arg_list()?.args();
        let ast::Expr::PathExpr(forwarded) = args.next()? else {
            return None;
        };
        if args.next().is_some() || forwarded.path()?.as_single_name_ref()?.text() != name.text() {
            return None;
        }
        let none_pattern = unparenthesized(none.pat()?)?;
        let none_value = plain_block_value(none.expr()?)?;
        Some(Self {
            range: match_range(&matching)?,
            questions: [
                ask(&matching.expr()?, Want::Type),
                ask(&matching, Want::Type),
                ask(
                    &some_pattern,
                    Want::StandardVariant(StandardVariant::OptionSome),
                ),
                ask(
                    &none_pattern,
                    Want::StandardVariant(StandardVariant::OptionNone),
                ),
                ask(&callee, Want::StandardVariant(StandardVariant::OptionSome)),
                ask(
                    &none_value,
                    Want::StandardVariant(StandardVariant::OptionNone),
                ),
            ],
            borrow: if binding.mut_token().is_some() {
                Borrow::Mutable
            } else {
                Borrow::Shared
            },
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.questions.iter().copied()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let [input, output, constructors @ ..] = self.questions;
        option_item(facts.type_of(input.span)?)?;
        if !matches!(
            option_item(facts.type_of(output.span)?)?,
            Type::Reference(_)
        ) || !constructors.into_iter().all(|ask| holds(facts, ask))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.borrow {
                Borrow::Shared => "manual implementation of `Option::as_ref`",
                Borrow::Mutable => "manual implementation of `Option::as_mut`",
            },
        })
    }
}

fn option_item(ty: &Type) -> Option<&Type> {
    let Type::Adt {
        origin: Origin::Builtin,
        path,
        arguments,
    } = ty
    else {
        return None;
    };
    if path != "option::Option" {
        return None;
    }
    arguments.first()
}

#[cfg(test)]
#[path = "tests/match_as_ref.rs"]
mod tests;
