use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Constant, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::chunks_exact_to_as_chunks",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    argument: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !crate::written_msrv::supports_at(node, (1, 88)) {
            return None;
        }
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if !matches!(call.name_ref()?.text(), "chunks_exact" | "chunks_exact_mut") {
            return None;
        }
        let requires_mut = call.name_ref()?.text() == "chunks_exact_mut";
        let list = call.arg_list()?;
        let mut arguments = list.args();
        let argument = arguments.next()?;
        if arguments.next().is_some()
            || !direct_slice_parameter(node, &call.receiver()?, requires_mut)
        {
            return None;
        }
        Some(Self { range: node.text_range(), argument: argument.syntax().text_range() })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.argument, Want::DirectConstant)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Some(Answer::Constant(Constant::Integer(count))) = facts.answer(self.argument, Want::DirectConstant) else {
            return None;
        };
        (*count > 0).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "using `chunks_exact` with a constant chunk size",
        })
    }
}

fn direct_slice_parameter(node: &SyntaxNode, receiver: &ast::Expr, requires_mut: bool) -> bool {
    let ast::Expr::PathExpr(path) = receiver else {
        return false;
    };
    let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
        return false;
    };
    node.ancestors().find_map(ast::Fn::cast).is_some_and(|function| {
        function
            .param_list()
            .into_iter()
            .flat_map(|list| list.params())
            .any(|parameter| {
                if !matches!(parameter.pat(), Some(ast::Pat::IdentPat(binding)) if binding.name().is_some_and(|binding_name| binding_name.text() == name.text())) {
                    return false;
                }
                matches!(parameter.ty(), Some(ast::Type::RefType(reference))
                    if (!requires_mut || reference.mut_token().is_some())
                        && matches!(reference.ty(), Some(ast::Type::SliceType(_))))
            })
    })
}

#[cfg(test)]
#[path = "tests/chunks_exact_to_as_chunks.rs"]
mod tests;
