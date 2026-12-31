//! Standard Drop trait objects in borrowed parameters and boxed aliases.
use ra_ap_syntax::{SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, StandardTrait, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "dyn_drop",
    groups: &[],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    box_path: Option<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(_node: &SyntaxNode) -> Option<Self> {
        None
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![crate::ask(self.range, Want::StandardTrait(StandardTrait::Drop))];
        asks.extend(
            self.box_path
                .map(|range| crate::ask(range, Want::BuiltinTypePath)),
        );
        asks
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let drop = crate::ask(self.range, Want::StandardTrait(StandardTrait::Drop));
        if !facts.holds(drop.span, drop.want) {
            return None;
        }
        if let Some(range) = self.box_path
            && !matches!(
                facts.answer(crate::span(range), Want::BuiltinTypePath),
                Some(Answer::Listed(Some(path))) if path == "boxed::Box"
            )
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "trait objects of the form `dyn Drop` are useless",
        })
    }
}

#[cfg(test)]
#[path = "tests/dyn_drop.rs"]
mod tests;
