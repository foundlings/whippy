use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast::{self, HasAttrs, HasName, HasVisibility}};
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
        let owner = node.parent().and_then(|list| list.parent());
        let eligible = match owner {
            Some(owner) if ast::Trait::can_cast(owner.kind()) => true,
            Some(owner) if ast::Impl::can_cast(owner.kind()) => true,
            Some(_) => function
                .visibility()
                .is_some_and(|visibility| visibility.syntax().text().starts_with("pub")),
            None => function
                .visibility()
                .is_some_and(|visibility| visibility.syntax().text().starts_with("pub")),
        };
        if !eligible {
            return None;
        }
        let mut inline = false;
        let mut external = function.abi().is_some();
        for attribute in function.attrs() {
            let text = attribute.syntax().text().to_string();
            inline |= text.trim_start_matches('#').trim_start().starts_with("[inline");
            external |= ["no_mangle", "export_name"].iter().any(|name| {
                text.contains(name)
            });
        }
        if inline || external {
            return None;
        }
        let name = function.name()?.syntax().text_range();
        Some(Self {
            range: crate::code_range(node),
            exported: crate::ask(name, Want::ExportedFunction),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.exported
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(facts.answer(self.exported.span, self.exported.want), Some(Answer::Holds(true)))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "missing `#[inline]` on a publicly callable function",
            })
    }
}
