//! Written assertions on an emptiness predicate.
use ra_ap_syntax::{ast, AstNode, SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::assert_is_empty",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    call: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MacroCall::cast(node.clone())?;
        let name = call.path()?.segment()?.name_ref()?;
        if !matches!(name.text(), "assert" | "debug_assert") {
            return None;
        }
        let contains_predicate = call
            .token_tree()?
            .syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .any(|token| token.text() == "is_empty");
        contains_predicate.then_some(Self {
            range: crate::code_range(node),
            call: node.text_range(),
        })
    }

    #[must_use]
    pub fn ask(self) -> Ask {
        crate::ask(self.call, Want::AssertionEmptiness)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let ask = self.ask();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            range: self.range,
            lint: &LINT,
            message: "the assertion checks emptiness without displaying the value on failure",
        })
    }
}

#[cfg(test)]
#[path = "tests/assert_is_empty.rs"]
mod tests;
