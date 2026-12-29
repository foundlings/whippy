//! Shared typed evidence for direct initialization and replacement calls.
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, InitTarget, StandardItem, Type, Want};
use whippy_levels::Lint;

pub struct Site {
    pub lint: &'static Lint<'static>,
    pub range: TextRange,
    pub message: &'static str,
    checks: Vec<(Ask, Expected)>,
}

enum Expected {
    Holds,
    NonPrimitive,
}

impl Site {
    pub(crate) fn new(
        lint: &'static Lint<'static>,
        range: TextRange,
        message: &'static str,
    ) -> Self {
        Self {
            lint,
            range,
            message,
            checks: Vec::new(),
        }
    }
    pub(crate) fn standard(&mut self, range: TextRange, item: StandardItem) {
        self.checks
            .push((crate::ask(range, Want::StandardItem(item)), Expected::Holds));
    }
    pub(crate) fn unsafe_uninit(&mut self, range: TextRange) {
        self.checks.push((
            crate::ask(range, Want::RequiresInitialization(InitTarget::Value)),
            Expected::Holds,
        ));
    }
    pub(crate) fn valid_vec_elements(&mut self, range: TextRange) {
        self.checks.push((
            crate::ask(
                range,
                Want::RequiresInitialization(InitTarget::VectorElement),
            ),
            Expected::Holds,
        ));
    }
    pub(crate) fn sized_box(&mut self, range: TextRange) {
        self.checks
            .push((crate::ask(range, Want::SizedBox), Expected::Holds));
    }
    pub(crate) fn empty_vector(&mut self, range: TextRange) {
        self.checks
            .push((crate::ask(range, Want::EmptyVector), Expected::Holds));
    }
    pub(crate) fn default_equivalent_borrow(&mut self, range: TextRange) {
        self.checks.push((
            crate::ask(range, Want::DefaultEquivalentBorrow),
            Expected::Holds,
        ));
    }
    pub(crate) fn default_equivalent(&mut self, range: TextRange) {
        self.checks.push((
            crate::ask(range, Want::DefaultEquivalentConstructor),
            Expected::Holds,
        ));
    }
    pub(crate) fn non_primitive(&mut self, range: TextRange) {
        self.checks
            .push((crate::ask(range, Want::Type), Expected::NonPrimitive));
    }
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.checks.iter().map(|(ask, _)| *ask)
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.checks
            .iter()
            .all(|(ask, expected)| match expected {
                Expected::Holds => {
                    matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true)))
                },
                Expected::NonPrimitive => matches!(
                    facts.answer(ask.span, ask.want),
                    Some(Answer::Type(Type::Adt { .. }))
                ),
            })
            .then_some(Candidate {
                lint: self.lint,
                range: self.range,
                message: self.message,
            })
    }
}
