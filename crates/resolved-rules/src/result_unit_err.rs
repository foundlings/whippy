use crate::written_types::{Path, Standard, unparen};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::result_unit_err",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site { pub range: TextRange, result: Path }

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let written = function.ret_type()?.ty()?;
        let ast::Type::PathType(path_type) = unparen(written)? else { return None; };
        let path = path_type.path()?;
        let result = Path::lower(&ast::Type::PathType(path_type.clone()), Standard::Result)?;
        let mut args = path.segment()?.generic_arg_list()?.generic_args();
        let _ = args.next()?;
        let second = args.next()?;
        let ast::GenericArg::TypeArg(error) = second else { return None; };
        if !matches!(unparen(error.ty()?)?, ast::Type::TupleType(tuple) if tuple.fields().next().is_none()) {
            return None;
        }
        Some(Self { range: TextRange::new(function.fn_token()?.text_range().start(), function.ret_type()?.syntax().text_range().end()), result })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> { [self.result.question()].into_iter() }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.result.resolves(facts).then_some(Candidate {
            lint: &LINT, range: self.range, message: "this returns a `Result` with unit as its error type",
        })
    }
}

#[cfg(test)]
#[path = "tests/result_unit_err.rs"]
mod tests;
