//! Find checked calls with matching unchecked alternatives.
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
    checked: Option<Ask>,
    option_unchecked: Ask,
    result_unchecked: Ask,
    sibling: Ask,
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
        let checked = match &receiver {
            ast::Expr::CallExpr(checked) => {
                let ast::Expr::PathExpr(path) = checked.expr()? else {
                    return None;
                };
                let target = path.path()?;
                let from_utf8 = target.segment()?.name_ref()?.text() == "from_utf8";
                if !from_utf8 && target.qualifier().is_none() {
                    return None;
                }
                from_utf8.then_some(Ask {
                    span: crate::pattern_sites::span(checked.syntax().text_range()),
                    want: Want::StringFact(StringFact::FromUtf8),
                })
            },
            ast::Expr::MethodCallExpr(_) => None,
            _ => return None,
        };
        Some(Self {
            range: unwrapping.syntax().text_range(),
            checked,
            option_unchecked: support::item(&unwrapping, StandardItem::OptionUnwrapUnchecked),
            result_unchecked: support::item(&unwrapping, StandardItem::ResultUnwrapUnchecked),
            sibling: Ask {
                span: crate::pattern_sites::span(receiver.syntax().text_range()),
                want: Want::UncheckedSibling,
            },
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        self.checked
            .into_iter()
            .chain([self.sibling, self.option_unchecked, self.result_unchecked])
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let utf8 = self.checked.is_some_and(|checked| holds(facts, checked))
            && holds(facts, self.result_unchecked);
        let message = if utf8 {
            "use the matching unchecked UTF-8 conversion"
        } else if holds(facts, self.sibling)
            && [self.option_unchecked, self.result_unchecked]
                .into_iter()
                .any(|ask| holds(facts, ask))
        {
            "use the matching unchecked sibling"
        } else {
            return None;
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_unwrap_unchecked.rs"]
mod tests;
