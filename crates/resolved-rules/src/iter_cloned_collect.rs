use crate::ask;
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
    collect: TextRange,
    copied: bool,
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
        let copied = match cloned.name_ref()?.text() {
            "cloned" => false,
            "copied" => true,
            _ => return None,
        };
        if cloned.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(iter) = cloned.receiver()? else {
            return None;
        };
        if iter.name_ref()?.text() != "iter" || iter.arg_list()?.args().next().is_some() {
            return None;
        }
        iter.receiver()?;
        let start = iter.dot_token()?.text_range().start();
        Some(Self {
            range: ra_ap_syntax::TextRange::new(start, call.syntax().text_range().end()),
            collect: call.syntax().text_range(),
            copied,
        })
    }

    pub fn asks(&self, output: &mut Vec<whippy_evidence::Ask>) {
        output.push(ask(self.collect, Want::SliceVecCollect));
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = ask(self.collect, Want::SliceVecCollect);
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: if self.copied {
                    "called `.iter().copied().collect()` on a slice to create a `Vec`"
                } else {
                    "called `.iter().cloned().collect()` on a slice to create a `Vec`"
                },
            })
    }
}

#[cfg(test)]
#[path = "tests/iter_cloned_collect.rs"]
mod tests;
