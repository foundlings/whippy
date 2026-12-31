use crate::written_types::{Path, Standard, unparen};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};

pub const DEFAULT_THRESHOLD: u64 = 128;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::result_large_err",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    result: Path,
    threshold: Ask,
    layout: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let written_type = if let Some(function) = ast::Fn::cast(node.clone()) {
            if node
                .parent()
                .and_then(|list| list.parent())
                .and_then(ast::Impl::cast)
                .is_some_and(|implementation| implementation.trait_().is_some())
            {
                return None;
            }
            function.ret_type()?.ty()?
        } else if let Some(closure) = ast::ClosureExpr::cast(node.clone()) {
            if closure.async_token().is_some() || closure.gen_token().is_some() {
                return None;
            }
            closure.ret_type()?.ty()?
        } else {
            return None;
        };
        let written = unparen(written_type)?;
        let ast::Type::PathType(path_type) = written else {
            return None;
        };
        let result = Path::lower(&ast::Type::PathType(path_type.clone()), Standard::Result)?;
        let mut args = path_type
            .path()?
            .segment()?
            .generic_arg_list()?
            .generic_args();
        let _ = args.next()?;
        let ast::GenericArg::TypeArg(error) = args.next()? else {
            return None;
        };
        let error_range = error.ty()?.syntax().text_range();
        let threshold = crate::ask(error_range, Want::WrittenTypeSmallerThan(DEFAULT_THRESHOLD));
        let layout = crate::ask(error_range, Want::WrittenTypeSmallerThan(u64::MAX));
        Some(Self {
            range: path_type.syntax().text_range(),
            result,
            threshold,
            layout,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.result.question(), self.threshold, self.layout].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let measured_large = matches!(
            facts.answer(self.threshold.span, self.threshold.want),
            Some(Answer::Holds(false))
        ) && matches!(
            facts.answer(self.layout.span, self.layout.want),
            Some(Answer::Holds(true))
        );
        (self.result.resolves(facts) && measured_large).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "the error type returned from this function is large",
        })
    }
}

#[cfg(test)]
#[path = "tests/result_large_err.rs"]
mod tests;
