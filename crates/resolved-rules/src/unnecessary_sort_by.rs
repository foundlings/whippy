use crate::{ask, code_range, container_type};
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
    receiver: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if !matches!(call.name_ref()?.text(), "sort_by" | "sort_unstable_by") {
            return None;
        }
        let ast::Expr::ClosureExpr(closure) = call.arg_list()?.args().next()? else {
            return None;
        };
        let parameters = closure.param_list()?.params().collect::<Vec<_>>();
        let [left, right] = parameters.as_slice() else {
            return None;
        };
        let (Some(ast::Pat::IdentPat(left)), Some(ast::Pat::IdentPat(right))) =
            (left.pat(), right.pat())
        else {
            return None;
        };
        if left.pat().is_some() || right.pat().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(compare) = closure.body()? else {
            return None;
        };
        if compare.name_ref()?.text() != "cmp"
            || compare.receiver()?.syntax().text() != left.name()?.syntax().text()
        {
            return None;
        }
        let argument = compare.arg_list()?.args().next()?;
        if argument.syntax().text() != right.name()?.syntax().text()
            || compare.arg_list()?.args().count() != 1
        {
            return None;
        }
        Some(Self {
            range: code_range(call.syntax()),
            receiver: call.receiver()?.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.receiver, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        container_type::is_primitive_vector(facts.answer(self.ask().span, Want::Type)).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "consider using `sort` instead of `sort_by`",
            },
        )
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_sort_by.rs"]
mod tests;
