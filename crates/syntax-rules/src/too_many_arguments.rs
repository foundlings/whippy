use ra_ap_syntax::{SyntaxNode, TextRange, ast, ast::HasName, AstNode};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub(super) static LINT: Lint<'static> = Lint {
    name: "clippy::too_many_arguments",
    groups: &["clippy::all", "clippy::complexity"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub enum Anchor {
    Declaration,
    Name,
}

pub struct Signature {
    pub(super) plain_async: bool,
    pub(super) attributes: Option<TextRange>,
    range: TextRange,
    name: TextRange,
    parameters: Vec<TextRange>,
}
impl Signature {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::Fn::can_cast(node.kind()) {
            return None;
        }
        let function = ast::Fn::cast(node.clone())?;
        let owner = node.parent()?;
        if function.abi().is_some() || ast::ExternItemList::can_cast(owner.kind()) {
            return None;
        }
        if ast::AssocItemList::can_cast(owner.kind())
            && owner
                .parent()
                .and_then(ast::Impl::cast)
                .is_some_and(|block| block.trait_().is_some())
        {
            return None;
        }
        let parameters = function
            .param_list()?
            .syntax()
            .children()
            .filter(|child| {
                ast::Param::can_cast(child.kind()) || ast::SelfParam::can_cast(child.kind())
            })
            .map(|p| p.text_range())
            .collect();
        let range = crate::item_span(node)?;
        let attributes = node
            .children()
            .filter_map(ast::Attr::cast)
            .all(|attr| {
                matches!(
                    attr.simple_name().as_deref(),
                    Some(
                        "allow"
                            | "expect"
                            | "warn"
                            | "deny"
                            | "forbid"
                            | "cfg"
                            | "doc"
                            | "inline"
                            | "must_use"
                    )
                )
            })
            .then(|| TextRange::new(node.text_range().start(), range.start()));
        Some(Self {
            plain_async: function.async_token().is_some()
                && function.body().is_some_and(|body| {
                    !body.syntax().descendants().any(|child| {
                        ast::Fn::can_cast(child.kind()) || ast::MacroCall::can_cast(child.kind())
                    })
                }),
            attributes,
            range,
            name: function.name()?.syntax().text_range(),
            parameters,
        })
    }
    #[must_use]
    pub fn check(&self, threshold: u64, excluded: &[TextRange]) -> Option<Candidate> {
        self.anchored(threshold, excluded, Anchor::Declaration)
    }

    #[must_use]
    pub fn anchored(
        &self,
        threshold: u64,
        excluded: &[TextRange],
        anchor: Anchor,
    ) -> Option<Candidate> {
        let count = self
            .parameters
            .iter()
            .filter(|param| !excluded.iter().any(|range| range.contains_range(**param)))
            .fold(0u64, |n, _| n.saturating_add(1));
        (count > threshold).then_some(Candidate {
            lint: &LINT,
            range: match anchor {
                Anchor::Declaration => self.range,
                Anchor::Name => self.name,
            },
            message: "this function has too many arguments",
        })
    }
}
#[cfg(test)]
#[path = "tests/too_many_arguments.rs"]
mod tests;
