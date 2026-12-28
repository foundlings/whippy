//! Recognize the direct `Option::and_then` implementation of `Option::filter`.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::{HasArgList, HasName}};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_filter",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    method: Ask,
    some: Ask,
    none: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "and_then" {
            return None;
        }
        let args = call.arg_list()?;
        let mut values = args.args();
        let ast::Expr::ClosureExpr(closure) = values.next()? else {
            return None;
        };
        if values.next().is_some() {
            return None;
        }
        let parameters = closure.param_list()?.params();
        let mut parameters = parameters;
        let parameter = parameters.next()?;
        if parameters.next().is_some() {
            return None;
        }
        let pattern = parameter.pat()?;
        let ast::Pat::IdentPat(binding) = pattern else {
            return None;
        };
        if binding.pat().is_some() || binding.ref_token().is_some() {
            return None;
        }
        let name = binding.name()?.text().to_string();
        let ast::Expr::IfExpr(branch) = support::plain_expr(closure.body()?)? else {
            return None;
        };
        let then_value = support::plain_expr(ast::Expr::BlockExpr(branch.then_branch()?))?;
        let else_value = match branch.else_branch()? {
            ast::ElseBranch::Block(block) => support::plain_expr(ast::Expr::BlockExpr(block))?,
            ast::ElseBranch::IfExpr(branch) => support::plain_expr(ast::Expr::IfExpr(branch))?,
        };
        let (some_body, none_body) =
            if support::constructor_argument(&then_value, "Some").is_some() {
                (then_value, else_value)
            } else if support::constructor_argument(&else_value, "Some").is_some() {
                (else_value, then_value)
            } else {
                return None;
            };
        let mapped = support::plain_expr(support::constructor_argument(&some_body, "Some")?)?;
        if !support::same_written_name(&mapped, &name) {
            return None;
        }
        Some(Self {
            range: call.name_ref()?.syntax().text_range(),
            method: support::item(&call, StandardItem::OptionAndThen),
            some: support::constructor_ask(&some_body, "Some")?,
            none: support::unit_variant_ask(&none_body, "None")?,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.method, self.some, self.none].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.questions().all(|ask| holds(facts, ask)) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of `Option::filter`",
        })
    }
}

#[cfg(test)]
#[path = "tests/manual_filter.rs"]
mod tests;
