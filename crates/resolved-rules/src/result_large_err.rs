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
    result: Path,
    threshold: Ask,
    layout: Ask,
    ok_variant: Option<Ask>,
    closure: bool,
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
                result: Path::lower_path(&path, Standard::Result)?,
                threshold: crate::ask(error_range, Want::WrittenTypeSmallerThan(DEFAULT_THRESHOLD)),
                layout: crate::ask(error_range, Want::WrittenTypeSmallerThan(u64::MAX)),
                ok_variant: Some(crate::ask(
                    call.syntax().text_range(),
                    Want::StandardItem(StandardItem::ResultOk),
                )),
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
        let (result_path, error) = result_and_error(&path_type)?;
        let result = Path::lower_path(&result_path, Standard::Result)?;
        let error_range = error.syntax().text_range();
        let threshold = crate::ask(error_range, Want::WrittenTypeSmallerThan(DEFAULT_THRESHOLD));
        let layout = crate::ask(error_range, Want::WrittenTypeSmallerThan(u64::MAX));
        Some(Self {
            range,
            result,
            threshold,
            layout,
            ok_variant: None,
            closure,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [Some(self.result.question()), Some(self.threshold), Some(self.layout)]
            .into_iter()
            .flatten()
            .chain(self.ok_variant)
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
        let standard_ok = self.ok_variant.is_none_or(|ask| {
            facts.answer(ask.span, ask.want) == Some(&Answer::Holds(true))
        });
        (self.result.resolves(facts) && measured_large && standard_ok).then_some(Candidate {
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

fn result_and_error(path_type: &ast::PathType) -> Option<(ast::Path, ast::Type)> {
    let path = path_type.path()?;
    let segment = path.segment()?;
    if segment.name_ref()?.text() == "Result" {
        let mut args = segment.generic_arg_list()?.generic_args();
        let _ = args.next()?;
        let ast::GenericArg::TypeArg(error) = args.next()? else {
            return None;
        };
        return Some((path, error.ty()?));
    }
    let name = segment.name_ref()?.text();
    let root = path_type.syntax().ancestors().last()?;
    let alias = root
        .descendants()
        .filter_map(ast::TypeAlias::cast)
        .find(|alias| alias.name().is_some_and(|id| id.text() == name))?;
    let parameters = alias.generic_param_list()?.generic_params().collect::<Vec<_>>();
    if parameters.len() != 1 || !matches!(parameters.first(), Some(ast::GenericParam::TypeParam(_))) {
        return None;
    }
    let ast::Type::PathType(target_type) = unparen(alias.ty()?)? else {
        return None;
    };
    let target = target_type.path()?;
    let target_segment = target.segment()?;
    if target_segment.name_ref()?.text() != "Result" {
        return None;
    }
    let mut args = target_segment.generic_arg_list()?.generic_args();
    let _ = args.next()?;
    let ast::GenericArg::TypeArg(error) = args.next()? else {
        return None;
    };
    Some((target, error.ty()?))
}

#[cfg(test)]
#[path = "tests/result_large_err.rs"]
mod tests;
