use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_inline_in_public_items",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    exported: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        function.body()?;
        let associated = node
            .parent()
            .and_then(ast::AssocItemList::cast)
            .and_then(|list| list.syntax().parent());
        let trait_impl = associated
            .clone()
            .and_then(ast::Impl::cast)
            .is_some_and(|item| item.trait_().is_some());
        let implicit = associated.is_some_and(|owner| {
            ast::Trait::can_cast(owner.kind())
                || ast::Impl::cast(owner).is_some_and(|item| item.trait_().is_some())
        });
        if !implicit
            && !function
                .visibility()
                .is_some_and(|v| matches!(v.kind(), ast::VisibilityKind::Pub))
        {
            return None;
        }
        if function.attrs().filter_map(|a| a.meta()).any(|meta| {
            let direct = if let ast::Meta::UnsafeMeta(wrapper) = meta {
                wrapper.meta()
            } else {
                Some(meta)
            };
            matches!(
                direct.and_then(|m| m.simple_name()).as_deref(),
                Some("inline" | "no_mangle" | "export_name")
            )
        }) {
            return None;
        }
        let name = function.name()?.syntax().text_range();
        Some(Self {
            range: crate::code_range(node),
            exported: crate::ask(
                name,
                if trait_impl {
                    Want::ExportedTraitMethod
                } else {
                    Want::ExportedFunction
                },
            ),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.exported
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.exported.span, self.exported.want),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "missing `#[inline]` on a publicly callable function",
        })
    }
}
