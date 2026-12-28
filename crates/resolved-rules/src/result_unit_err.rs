use crate::written_types::{Path, Standard, unparen};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasName, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::result_unit_err",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    result: Path,
    exported: Ask,
    no_std_before_core_result: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        if node
            .parent()
            .and_then(|list| list.parent())
            .and_then(ast::Impl::cast)
            .is_some_and(|implementation| implementation.trait_().is_some())
        {
            return None;
        }
        let exported = crate::ask(
            function.name()?.syntax().text_range(),
            Want::ExportedFunction,
        );
        let source = node.ancestors().last()?;
        let no_std = source
            .children()
            .filter_map(ast::Attr::cast)
            .filter(|attribute| attribute.syntax().text().to_string().starts_with("#!["))
            .filter_map(|attribute| attribute.meta())
            .any(|meta| {
                meta.path()
                    .is_some_and(|path| path.syntax().text().to_string() == "no_std")
            });
        let no_std_before_core_result = no_std
            && !crate::operator_site::msrv_at_least(node, (1, 81));
        let written = function.ret_type()?.ty()?;
        let ast::Type::PathType(path_type) = unparen(written)? else {
            return None;
        };
        let path = path_type.path()?;
        let result = Path::lower(&ast::Type::PathType(path_type.clone()), Standard::Result)?;
        let mut args = path.segment()?.generic_arg_list()?.generic_args();
        let _ = args.next()?;
        let second = args.next()?;
        let ast::GenericArg::TypeArg(error) = second else {
            return None;
        };
        if !matches!(unparen(error.ty()?)?, ast::Type::TupleType(tuple) if tuple.fields().next().is_none())
        {
            return None;
        }
        Some(Self {
            range: TextRange::new(
                crate::code_range(node).start(),
                function.ret_type()?.syntax().text_range().end(),
            ),
            result,
            exported,
            no_std_before_core_result,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.result.question(), self.exported].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (!self.no_std_before_core_result
            && facts.holds(self.exported.span, self.exported.want)
            && self.result.resolves(facts))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "this returns a `Result<_, ()>`",
            })
    }
}

#[cfg(test)]
#[path = "tests/result_unit_err.rs"]
mod tests;
