//! A Result filtered through its own ok method can be matched directly.
use crate::pattern_sites::{ask, holds, tuple_field, unparenthesized, variant_pattern_name};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, StandardVariant, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_result_ok",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct ResultCondition {
    pub range: TextRange,
    questions: [Ask; 3],
}

impl ResultCondition {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let condition = ast::LetExpr::cast(node.clone())?;
        let parent = node.parent()?;
        let start = if let Some(branch) = ast::IfExpr::cast(parent.clone()) {
            branch.if_token()?
        } else {
            ast::WhileExpr::cast(parent)?.while_token()?
        };
        let pattern = unparenthesized(condition.pat()?)?;
        let ast::Pat::TupleStructPat(tuple) = &pattern else {
            return None;
        };
        tuple_field(tuple)?;
        if variant_pattern_name(&pattern).as_deref() != Some("Some") {
            return None;
        }
        let ast::Expr::MethodCallExpr(call) = condition.expr()? else {
            return None;
        };
        if call.name_ref()?.text() != "ok" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        Some(Self {
            range: TextRange::new(start.text_range().start(), call.syntax().text_range().end()),
            questions: [
                ask(&call, Want::Definition),
                ask(&call.receiver()?, Want::Type),
                ask(&pattern, Want::StandardVariant(StandardVariant::OptionSome)),
            ],
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.questions.iter().copied()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let [call, receiver, variant] = self.questions;
        if !matches!(facts.definition(call.span), Some(Definition::Method {
            owner: Owner::Inherent { origin: Origin::Builtin, path },
            name,
        }) if path == "result::Result" && name == "ok")
            || !matches!(facts.type_of(receiver.span), Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "result::Result")
            || !holds(facts, variant)
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "matching on `Some` with `ok()` is redundant",
        })
    }
}

#[cfg(test)]
#[path = "tests/match_result_ok.rs"]
mod tests;
