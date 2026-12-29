use ra_ap_syntax::{SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_levels::{Level, Lint};

use crate::float_infinities::{Classification, question};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_is_infinite",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    pair: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let pair = question(node, Classification::Infinite)?;
        Some(Self {
            range: node.text_range(),
            pair,
        })
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 1] {
        [self.pair]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.pair.span, self.pair.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "manually checking if a float is infinite",
            })
    }
}

#[cfg(test)]
#[path = "tests/manual_is_infinite.rs"]
mod tests;
