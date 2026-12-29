use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::excessive_nesting",
    groups: &["clippy::complexity", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
#[derive(Clone, Copy)]
pub struct Site {
    range: TextRange,
    depth: u64,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::BlockExpr::can_cast(node.kind()) {
            return None;
        }
        let depth = u64::try_from(
            node.ancestors()
                .filter(|ancestor| ast::BlockExpr::can_cast(ancestor.kind()))
                .count(),
        )
        .ok()?;
        Some(Self {
            range: node.text_range(),
            depth,
        })
    }

    #[must_use]
    pub fn check(&self, threshold: u64) -> Option<Candidate> {
        (threshold > 0 && self.depth == threshold.saturating_add(1)).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this block is too nested",
        })
    }
}

#[cfg(test)]
#[path = "tests/excessive_nesting.rs"]
mod tests;
