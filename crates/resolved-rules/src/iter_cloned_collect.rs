use crate::{ask, container_type};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::iter_cloned_collect",
    groups: &["clippy::perf", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    source: TextRange,
    result: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "collect" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(cloned) = call.receiver()? else {
            return None;
        };
        if cloned.name_ref()?.text() != "cloned" || cloned.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(iter) = cloned.receiver()? else {
            return None;
        };
        if iter.name_ref()?.text() != "iter" || iter.arg_list()?.args().next().is_some() {
            return None;
        }
        let source = iter.receiver()?;
        let start = iter.dot_token()?.text_range().start();
        Some(Self {
            range: ra_ap_syntax::TextRange::new(start, call.syntax().text_range().end()),
            source: source.syntax().text_range(),
            result: call.syntax().text_range(),
        })
    }

    pub fn asks(&self, output: &mut Vec<whippy_evidence::Ask>) {
        output.push(ask(self.source, Want::Type));
        output.push(ask(self.result, Want::Type));
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let source_ask = ask(self.source, Want::Type);
        let result_ask = ask(self.result, Want::Type);
        let source = facts.answer(source_ask.span, source_ask.want);
        let result = facts.answer(result_ask.span, result_ask.want);
        (container_type::is_vector(source) && container_type::is_vector(result)).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "called `.iter().cloned().collect()` on a slice to create a `Vec`",
            },
        )
    }
}

#[cfg(test)]
#[path = "tests/iter_cloned_collect.rs"]
mod tests;
