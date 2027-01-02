use crate::written_types::{Path, Standard, only_argument, shared_reference};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasVisibility};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::ref_option",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    edit: TextRange,
    option: Path,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        if function.visibility().is_some()
            || function.body().is_none()
            || node
                .ancestors()
                .any(|n| ast::Impl::can_cast(n.kind()) || ast::Trait::can_cast(n.kind()))
        {
            return None;
        }
        let mut affected = function
            .param_list()?
            .params()
            .filter_map(|parameter| parameter.ty())
            .chain(function.ret_type().and_then(|ret| ret.ty()))
            .filter(needs_reference_option);
        let ty = affected.next()?;
        if affected.next().is_some() {
            return None;
        }
        let inner = shared_reference(&ty)?;
        let option = Path::lower(&inner, Standard::Option)?;
        let argument = only_argument(&inner)?;
        let ast::Type::RefType(reference) = &ty else {
            return None;
        };
        let lifetime = reference.lifetime().map_or_else(String::new, |lifetime| {
            format!("{} ", lifetime.syntax().text())
        });
        let ast::Type::PathType(path_type) = &inner else {
            return None;
        };
        let path = path_type.path()?;
        let end = path.segment()?.name_ref()?.syntax().text_range().end();
        let written = path
            .syntax()
            .text()
            .slice(..end - path.syntax().text_range().start());
        let replacement = format!("{}<&{lifetime}{}>", written, argument.syntax().text());
        Some(Self {
            range: crate::code_range(node),
            edit: ty.syntax().text_range(),
            option,
            replacement,
        })
    }

    #[must_use]
    pub fn questions(&self) -> [Ask; 1] {
        [self.option.question()]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        self.option.resolves(facts).then(|| {
            (
                Candidate {
                    lint: &LINT,
                    range: self.range,
                    message: "it is more idiomatic to use `Option<&T>` instead of `&Option<T>`",
                },
                crate::SourceEdit {
                    range: self.edit,
                    replacement: self.replacement.clone(),
                },
            )
        })
    }
}

fn needs_reference_option(ty: &ast::Type) -> bool {
    let Some(inner) = shared_reference(ty) else {
        return false;
    };
    let Some(option) = Path::lower(&inner, Standard::Option) else {
        return false;
    };
    let Some(argument) = only_argument(&inner) else {
        return false;
    };
    !matches!(argument, ast::Type::RefType(_)) && option.may_match(&[])
}

#[cfg(test)]
#[path = "tests/ref_option.rs"]
mod tests;
