use ra_ap_syntax::{AstNode, TextRange, SyntaxNode, ast};
use ra_ap_syntax::ast::{HasAttrs, HasVisibility};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    pub ask: Ask,
}

impl Site {
    /// A written public method with an explicit `Self` return and a receiver.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let owner = node.parent()?.parent()?;
        let trait_method = ast::Trait::can_cast(owner.kind());
        let implementation = ast::Impl::cast(owner.clone());
        if !trait_method
            && implementation
                .as_ref()
                .is_none_or(|block| block.trait_().is_some())
        {
            return None;
        }
        let public = trait_method
            || function
                .visibility()
                .is_some_and(|visibility| visibility.syntax().text().to_string() == "pub");
        let receiver = function.param_list()?.self_param().is_some();
        let returns_self = function
            .ret_type()
            .and_then(|return_type| return_type.ty())
            .is_some_and(|ty| {
                matches!(&ty, ast::Type::PathType(path) if path.path().is_some_and(|path| path.syntax().text() == "Self"))
            });
        let annotated = function.attrs().any(|attribute| {
            attribute
                .simple_name()
                .is_some_and(|name| name == "must_use")
        });
        if !public || !receiver || !returns_self || annotated {
            return None;
        }
        Some(Self {
            range: crate::code_range(node),
            ask: crate::ask(node.text_range(), Want::SelfNeedsMustUse),
        })
    }
    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.ask
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.ask.span, self.ask.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "missing `#[must_use]` attribute on a method returning `Self`",
            })
    }
}

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::return_self_not_must_use",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[cfg(test)]
#[path = "tests/return_self_not_must_use.rs"]
mod tests;
