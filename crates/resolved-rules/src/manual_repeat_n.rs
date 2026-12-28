use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_repeat_n",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    repeat: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !crate::written_msrv::supports_at(node, (1, 82)) {
            return None;
        }
        let take = ast::MethodCallExpr::cast(node.clone())?;
        if take.name_ref()?.text() != "take" || take.arg_list()?.args().count() != 1 {
            return None;
        }
        let ast::Expr::CallExpr(repeat) = take.receiver()? else {
            return None;
        };
        let ast::Expr::PathExpr(path) = repeat.expr()? else {
            return None;
        };
        let spelling = path.syntax().text().to_string();
        let imported = spelling == "repeat"
            && node.ancestors().last().is_some_and(|root| {
                let text = root.text().to_string();
                text.contains("use std::iter::repeat;")
                    || text.contains("use core::iter::repeat;")
            });
        if !(matches!(spelling.as_str(), "std::iter::repeat" | "core::iter::repeat") || imported)
            || repeat.arg_list()?.args().count() != 1
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            repeat: repeat.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.repeat, Want::StandardRepeat)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts.holds(self.repeat, Want::StandardRepeat).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this `repeat().take()` can be written more concisely",
        })
    }
}

#[cfg(test)]
#[path = "tests/manual_repeat_n.rs"]
mod tests;
