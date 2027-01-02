//! Detect private function definitions with exactly one resolved path use.
use ra_ap_syntax::ast::{HasAttrs, HasName, HasVisibility};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::single_call_fn",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    definition: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        if function.name().is_none() || function.body().is_none() || function.visibility().is_some()
        {
            return None;
        }
        if function
            .syntax()
            .ancestors()
            .find_map(ast::Impl::cast)
            .is_some_and(|implementation| implementation.trait_().is_some())
        {
            return None;
        }
        if function
            .attrs()
            .any(|attribute| matches!(attribute.simple_name().as_deref(), Some("test" | "bench")))
            || function
                .syntax()
                .ancestors()
                .filter_map(ast::AnyHasAttrs::cast)
                .any(|item| {
                    item.attrs().any(|attribute| {
                        attribute.simple_name().as_deref() == Some("cfg")
                            && attribute
                                .syntax()
                                .text()
                                .to_string()
                                .split_whitespace()
                                .collect::<String>()
                                == "#[cfg(test)]"
                    })
                })
        {
            return None;
        }
        let definition = node.text_range();
        let start = node
            .children_with_tokens()
            .find(|part| !part.kind().is_trivia() && part.kind() != ra_ap_syntax::SyntaxKind::ATTR)?
            .text_range()
            .start();
        Some(Self {
            range: TextRange::new(start, definition.end()),
            definition,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.definition, Want::SingleCallFn)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.question().span, Want::SingleCallFn)?,
            Answer::Holds(true)
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this function is only used once",
        })
    }
}

#[cfg(test)]
#[path = "tests/single_call_fn.rs"]
mod tests;
