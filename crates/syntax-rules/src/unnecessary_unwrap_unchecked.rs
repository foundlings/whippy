//! Prefer the standard unchecked UTF-8 conversion over checking then unwrapping.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem, StringFact, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_unwrap_unchecked",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    checked: Ask,
    unchecked: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let unwrapping = ast::MethodCallExpr::cast(node.clone())?;
        if unwrapping.name_ref()?.text() != "unwrap_unchecked"
            || unwrapping.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let receiver = support::plain_expr(unwrapping.receiver()?)?;
        let ast::Expr::CallExpr(checked) = receiver else {
            return None;
        };
        let ast::Expr::PathExpr(path) = checked.expr()? else {
            return None;
        };
        if path.path()?.segment()?.name_ref()?.text() != "from_utf8" {
            return None;
        }
        Some(Self {
            range: unwrapping.syntax().text_range(),
            checked: Ask {
                span: crate::pattern_sites::span(checked.syntax().text_range()),
                want: Want::StringFact(StringFact::FromUtf8),
            },
            unchecked: support::item(&unwrapping, StandardItem::ResultUnwrapUnchecked),
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.checked, self.unchecked].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.questions().all(|ask| holds(facts, ask)) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "use the matching unchecked UTF-8 conversion",
        })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_unwrap_unchecked.rs"]
mod tests;
