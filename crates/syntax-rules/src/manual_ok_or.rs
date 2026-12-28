//! Recognize `Option::map_or(Err(error), Ok)` as `Option::ok_or`.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_ok_or",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    method: Ask,
    ok: Ask,
    err: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "map_or" {
            return None;
        }
        let args = call.arg_list()?;
        let mut values = args.args();
        let error = support::plain_expr(values.next()?)?;
        let ok = support::plain_expr(values.next()?)?;
        if values.next().is_some() {
            return None;
        }
        let err = support::constructor_ask(&error, "Err")?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only the Ok constructor or a forwarding closure preserve the payload"
        )]
        let ok = match &ok {
            ast::Expr::PathExpr(_) => support::constructor_path_ask(&ok, "Ok")?,
            ast::Expr::ClosureExpr(closure) => {
                let parameters = closure.param_list()?.params();
                let mut parameters = parameters;
                let parameter = parameters.next()?;
                if parameters.next().is_some() {
                    return None;
                }
                let ast::Pat::IdentPat(binding) = parameter.pat()? else {
                    return None;
                };
                if binding.ref_token().is_some() || binding.pat().is_some() {
                    return None;
                }
                let name = binding.name()?.text().to_string();
                let body = support::plain_expr(closure.body()?)?;
                let mapped = support::plain_expr(support::constructor_argument(&body, "Ok")?)?;
                if !support::same_written_name(&mapped, &name) {
                    return None;
                }
                support::constructor_ask(&body, "Ok")?
            },
            _ => return None,
        };
        let receiver = call.receiver()?;
        let range = TextRange::new(
            receiver.syntax().text_range().start(),
            call.syntax().text_range().end(),
        );
        Some(Self {
            range,
            method: support::item(&call, StandardItem::OptionMapOr),
            ok,
            err,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.method, self.ok, self.err].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.questions().all(|ask| holds(facts, ask)) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this pattern reimplements `Option::ok_or`",
        })
    }
}

#[cfg(test)]
#[path = "tests/manual_ok_or.rs"]
mod tests;
