//! Shared question and location types for written trait impl checks.
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, ImplementationCheck, Span, Want};
use whippy_levels::Lint;

#[derive(Clone, Copy)]
pub(crate) enum Location {
    Direct(TextRange),
    Derived,
    DirectWithDerive(TextRange),
}

pub struct Site {
    pub lint: &'static Lint<'static>,
    pub owner: TextRange,
    pub required_allow: Option<&'static Lint<'static>>,
    check: ImplementationCheck,
    location: Location,
    message: &'static str,
    pub(crate) body_edit: Option<BodyEdit>,
}

pub enum BodyEdit {
    Remove(TextRange),
    Replace(crate::SourceEdit),
}

impl BodyEdit {
    #[must_use]
    pub fn range(&self) -> TextRange {
        match self {
            Self::Remove(range) => *range,
            Self::Replace(edit) => edit.range,
        }
    }
}

pub struct Finding<'a> {
    pub candidate: Candidate,
    /// A derive paired with a manual impl may suppress or fulfill the check.
    pub companion: Option<TextRange>,
    pub edit: Option<&'a BodyEdit>,
}

impl Site {
    pub(crate) fn new(
        implementation: &ast::Impl,
        check: ImplementationCheck,
        location: Location,
        lint: &'static Lint<'static>,
        message: &'static str,
    ) -> Self {
        Self {
            lint,
            owner: implementation.syntax().text_range(),
            required_allow: None,
            check,
            location,
            message,
            body_edit: None,
        }
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.owner, Want::TraitImplementation(self.check))
    }

    #[must_use]
    pub fn edit_question(&self) -> Option<Ask> {
        self.body_edit.as_ref().map(|_| {
            let check = match self.check {
                ImplementationCheck::CloneOnCopy => self.check,
                _ => ImplementationCheck::PartialOrdBodyEdit,
            };
            crate::ask(self.owner, Want::TraitImplementation(check))
        })
    }

    #[must_use]
    pub fn active_range(&self) -> TextRange {
        match self.location {
            Location::Direct(range) | Location::DirectWithDerive(range) => range,
            Location::Derived => self.owner,
        }
    }

    #[must_use]
    pub fn uses_derive_location(&self) -> bool {
        matches!(self.location, Location::Derived)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Finding<'_>> {
        let question = self.ask();
        let answer = facts.answer(question.span, question.want)?;
        let (range, companion) = match (self.location, answer) {
            (Location::Direct(range), Answer::Holds(true)) => (range, None),
            (Location::Derived, Answer::Spans(spans)) => (span_range(spans.first()?)?, None),
            (Location::DirectWithDerive(range), Answer::Spans(spans)) => {
                (range, Some(span_range(spans.first()?)?))
            },
            _ => return None,
        };
        Some(Finding {
            candidate: Candidate {
                lint: self.lint,
                range,
                message: self.message,
            },
            companion,
            edit: self.body_edit.as_ref().filter(|_| {
                self.edit_question()
                    .is_some_and(|ask| facts.holds(ask.span, ask.want))
            }),
        })
    }
}

fn span_range(span: &Span) -> Option<TextRange> {
    (span.start < span.end).then(|| TextRange::new(span.start.into(), span.end.into()))
}

pub(crate) fn automatically_derived(implementation: &ast::Impl) -> bool {
    implementation
        .attrs()
        .any(|attr| attr.simple_name().as_deref() == Some("automatically_derived"))
}
