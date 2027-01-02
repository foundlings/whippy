use crate::written_types::{Path, Standard, unparen};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, StandardItem, Want};

pub const DEFAULT_THRESHOLD: u64 = 128;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::result_large_err",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    identity: Identity,
    closure: bool,
}

enum Identity {
    Written(Path, Ask, Ask, Ask),
    Constructor(Ask, Ask, Ask),
    Alias(Ask),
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
            if let Some(return_type) = closure.ret_type().and_then(|ret| ret.ty()) {
                return Self::from_written_type(return_type, true);
            }
            let ast::Expr::CallExpr(call) = closure.body()? else {
                return None;
            };
            let ast::Expr::PathExpr(path_expr) = call.expr()? else {
                return None;
            };
            let path = path_expr.path()?;
            let segment = path.segment()?;
            if segment.name_ref()?.text() != "Ok" {
                return None;
            }
            let mut args = segment.generic_arg_list()?.generic_args();
            let _ = args.next()?;
            let ast::GenericArg::TypeArg(error) = args.next()? else {
                return None;
            };
            if args.next().is_some() {
                return None;
            }
            let error = error.ty()?;
            let error_range = error.syntax().text_range();
            return Some(Self {
                range: closure.syntax().text_range(),
                identity: Identity::Constructor(
                    crate::ask(
                        call.syntax().text_range(),
                        Want::StandardItem(StandardItem::ResultOk),
                    ),
                    crate::ask(error_range, Want::WrittenTypeSmallerThan(DEFAULT_THRESHOLD)),
                    crate::ask(error_range, Want::WrittenTypeSmallerThan(u64::MAX)),
                ),
                closure: true,
            });
        } else {
            return None;
        };
        Self::from_written_type(written_type, false)
    }

    fn from_written_type(written_type: ast::Type, closure: bool) -> Option<Self> {
        let range = written_type.syntax().text_range();
        let written = unparen(written_type)?;
        let ast::Type::PathType(path_type) = written else {
            return None;
        };
        let path = path_type.path()?;
        let mut args = path.segment()?.generic_arg_list()?.generic_args();
        let ast::GenericArg::TypeArg(_) = args.next()? else {
            return None;
        };
        let identity = match args.next() {
            Some(ast::GenericArg::TypeArg(error)) => {
                let range = error.ty()?.syntax().text_range();
                Identity::Written(
                    Path::lower_path(&path, Standard::Result)?,
                    crate::ask(range, Want::WrittenTypeSmallerThan(DEFAULT_THRESHOLD)),
                    crate::ask(range, Want::WrittenTypeSmallerThan(u64::MAX)),
                    crate::ask(range, Want::GenericErrorLarge),
                )
            },
            None if !closure && !written_type_is_method(&path_type) => Identity::Alias(crate::ask(
                path_type.syntax().text_range(),
                Want::LargeResultAlias(DEFAULT_THRESHOLD),
            )),
            _ => return None,
        };
        Some(Self {
            range,
            identity,
            closure,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        match &self.identity {
            Identity::Written(path, threshold, layout, generic) => [
                Some(path.question()),
                Some(*threshold),
                Some(*layout),
                Some(*generic),
            ],
            Identity::Constructor(ok, threshold, layout) => {
                [Some(*ok), Some(*threshold), Some(*layout), None]
            },
            Identity::Alias(ask) => [Some(*ask), None, None, None],
        }
        .into_iter()
        .flatten()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let holds = |ask: &Ask| facts.holds(ask.span, ask.want);
        let large = |threshold: &Ask, layout: &Ask| {
            facts.answer(threshold.span, threshold.want) == Some(&Answer::Holds(false))
                && holds(layout)
        };
        let proven = match &self.identity {
            Identity::Written(path, threshold, layout, generic) => {
                path.resolves(facts)
                    && (large(threshold, layout) || facts.holds(generic.span, generic.want))
            },
            Identity::Constructor(ok, threshold, layout) => holds(ok) && large(threshold, layout),
            Identity::Alias(ask) => holds(ask),
        };
        proven.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: if self.closure {
                "the `Err`-variant returned from this closure is very large"
            } else {
                "the `Err`-variant returned from this function is very large"
            },
        })
    }
}

fn written_type_is_method(ty: &ast::PathType) -> bool {
    ty.syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .and_then(|function| function.syntax().parent())
        .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()))
}

#[cfg(test)]
#[path = "tests/result_large_err.rs"]
mod tests;
