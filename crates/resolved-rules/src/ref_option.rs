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
    option: Path,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let ty = ast::Type::cast(node.clone())?;
        let inner = shared_reference(&ty)?;
        if shared_reference(&inner).is_some() {
            return None;
        }
        let option = Path::lower(&inner, Standard::Option)?;
        let argument = only_argument(&inner)?;
        let ast::Type::RefType(reference) = &ty else {
            return None;
        };
        let function = node.ancestors().find_map(ast::Fn::cast)?;
        if function.visibility().is_some() {
            return None;
        }
        let signature = function.param_list()?;
        let affected = signature
            .params()
            .filter_map(|parameter| parameter.ty())
            .chain(function.ret_type().and_then(|ret| ret.ty()))
            .filter(|candidate| needs_reference_option(candidate))
            .count();
        if affected != 1 {
            return None;
        }
        let lifetime = reference
            .lifetime()
            .map_or_else(String::new, |lifetime| format!("{} ", lifetime.syntax().text()));
        let ast::Type::PathType(path_type) = &inner else {
            return None;
        };
        let path = path_type.path()?;
        let replacement = format!("{}<{lifetime}&{}>", path.syntax().text(), argument.syntax().text());
        Some(Self {
            range: ty.syntax().text_range(),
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
                    range: self.range,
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
    shared_reference(&argument).is_none() && option.may_match(&[])
}

#[cfg(test)]
#[path = "tests/ref_option.rs"]
mod tests;
