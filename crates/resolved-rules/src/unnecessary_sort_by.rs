use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_sort_by",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    suggestion: Suggestion,
}

enum Suggestion {
    Stable,
    Unstable,
    StableKey,
    UnstableKey,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        let unstable = match call.name_ref()?.text() {
            "sort_by" => false,
            "sort_unstable_by" => true,
            _ => return None,
        };
        let ast::Expr::ClosureExpr(closure) = call.arg_list()?.args().next()? else {
            return None;
        };
        let parameters = closure.param_list()?.params().collect::<Vec<_>>();
        let [left, right] = parameters.as_slice() else {
            return None;
        };
        let ast::Expr::MethodCallExpr(compare) = closure.body()? else {
            return None;
        };
        if compare.name_ref()?.text() != "cmp" {
            return None;
        }
        let mut arguments = compare.arg_list()?.args();
        let argument = arguments.next()?;
        if arguments.next().is_some() {
            return None;
        }
        let receiver = compare.receiver()?;
        let direct = match (left.pat()?, right.pat()?) {
            (ast::Pat::IdentPat(left), ast::Pat::IdentPat(right)) => {
                if left.pat().is_some() || right.pat().is_some() {
                    return None;
                }
                let left = left.name()?;
                let right = right.name()?;
                if receiver.syntax().text() == right.syntax().text()
                    && argument.syntax().text() == left.syntax().text()
                {
                    return None;
                }
                receiver.syntax().text() == left.syntax().text()
                    && argument.syntax().text() == right.syntax().text()
            },
            _ => false,
        };
        Some(Self {
            range: code_range(call.syntax()),
            suggestion: match (direct, unstable) {
                (true, false) => Suggestion::Stable,
                (true, true) => Suggestion::Unstable,
                (false, false) => Suggestion::StableKey,
                (false, true) => Suggestion::UnstableKey,
            },
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.range, Want::EquivalentSortKeys)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.ask();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.suggestion {
                Suggestion::Stable => "consider using `sort`",
                Suggestion::Unstable => "consider using `sort_unstable`",
                Suggestion::StableKey => "consider using `sort_by_key`",
                Suggestion::UnstableKey => "consider using `sort_unstable_by_key`",
            },
        })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_sort_by.rs"]
mod tests;
