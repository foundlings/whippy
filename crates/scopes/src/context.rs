use std::rc::Rc;
use ra_ap_syntax::TextRange;
use whippy_levels::{Lint, Levels};
use crate::{Decision, Frame, Target};

#[derive(Default)]
pub struct Context<'a> {
    inherited: Vec<Rc<Frame<'a>>>,
    local: Vec<(TextRange, Rc<Frame<'a>>)>,
}
pub enum Coverage {
    Complete,
    Incomplete,
}
pub enum Assessment<'a> {
    Unchecked(&'a Target),
    Unfulfilled(&'a Target),
}

impl<'a> Context<'a> {
    #[must_use]
    pub fn child(&self, range: TextRange) -> Self {
        Self {
            inherited: self.at(range).map(Rc::clone).collect(),
            local: Vec::new(),
        }
    }
    fn at(&self, range: TextRange) -> impl Iterator<Item = &Rc<Frame<'a>>> {
        self.inherited.iter().chain(
            self.local
                .iter()
                .filter_map(move |(outer, frame)| outer.contains_range(range).then_some(frame)),
        )
    }
    pub fn push(&mut self, range: TextRange, frame: Frame<'a>) {
        if frame.0.is_empty() {
            return;
        }
        self.local.push((range, Rc::new(frame)));
    }
    #[must_use]
    pub fn record(&self, range: TextRange, levels: &Levels, lint: &Lint<'_>) -> Decision {
        let frames = self.at(range).map(AsRef::as_ref).collect::<Vec<_>>();
        crate::record(levels, lint, &frames)
    }
    /// A predicate is checked in its parent's scope before its own item exists.
    #[must_use]
    pub fn record_condition(&self, owner: TextRange, levels: &Levels, lint: &Lint<'_>) -> Decision {
        let enclosing = self.local.iter().filter_map(|(outer, frame)| {
            (*outer != owner && outer.contains_range(owner)).then_some(frame)
        });
        let frames = self
            .inherited
            .iter()
            .chain(enclosing)
            .map(AsRef::as_ref)
            .collect::<Vec<_>>();
        crate::record(levels, lint, &frames)
    }

    /// Checking a potential site must not satisfy an expectation.
    #[must_use]
    pub fn preview(&self, range: TextRange, levels: &Levels, lint: &Lint<'_>) -> Decision {
        let frames = self.at(range).map(AsRef::as_ref).collect::<Vec<_>>();
        crate::decide(levels, lint, &frames, crate::Operation::Preview)
    }
    #[must_use]
    pub fn fulfilled(&self, range: TextRange) -> bool {
        self.local.iter().any(|(_, frame)| frame.fulfilled(range))
    }

    pub fn pending(&self) -> impl Iterator<Item = &Target> {
        self.local.iter().flat_map(|(_, frame)| frame.pending())
    }
    pub fn assess(
        &self,
        coverage: impl Fn(&str) -> Coverage,
    ) -> impl Iterator<Item = Assessment<'_>> {
        self.pending()
            .map(move |target| match coverage(&target.name) {
                Coverage::Complete => Assessment::Unfulfilled(target),
                Coverage::Incomplete => Assessment::Unchecked(target),
            })
    }
}
#[cfg(test)]
#[path = "tests/context.rs"]
mod tests;
