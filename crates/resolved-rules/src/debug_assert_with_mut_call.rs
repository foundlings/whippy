//! Calls that require mutable arguments inside debug assertions.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::debug_assert_with_mut_call",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    call: TextRange,
    kind: AssertionKind,
}

#[derive(Clone, Copy)]
enum AssertionKind {
    Predicate,
    Equal,
    NotEqual,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MacroCall::cast(node.clone())?;
        let name = call.path()?.segment()?.name_ref()?;
        let kind = match name.text() {
            "debug_assert" => AssertionKind::Predicate,
            "debug_assert_eq" => AssertionKind::Equal,
            "debug_assert_ne" => AssertionKind::NotEqual,
            _ => return None,
        };
        Some(Self {
            range: node.text_range(),
            call: node.text_range(),
            kind,
        })
    }

    #[must_use]
    pub fn question(self) -> Ask {
        Ask {
            span: Span {
                start: self.call.start().into(),
                end: self.call.end().into(),
            },
            want: Want::DebugAssertionMutation,
        }
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Vec<Candidate> {
        let ask = self.question();
        let Some(Answer::DebugAssertionMutations(evidence)) = facts.answer(ask.span, ask.want)
        else {
            return Vec::new();
        };
        evidence
            .calls
            .iter()
            .map(|span| Candidate {
                lint: &LINT,
                range: TextRange::new(span.start.into(), span.end.into()),
                message: match self.kind {
                    AssertionKind::Predicate => {
                        "do not call a function with mutable arguments inside of `debug_assert!`"
                    },
                    AssertionKind::Equal => {
                        "do not call a function with mutable arguments inside of `debug_assert_eq!`"
                    },
                    AssertionKind::NotEqual => {
                        "do not call a function with mutable arguments inside of `debug_assert_ne!`"
                    },
                },
            })
            .collect()
    }

    #[must_use]
    pub fn unresolved<'a>(self, facts: &'a Facts) -> &'a [Span] {
        match facts.answer(self.question().span, Want::DebugAssertionMutation) {
            Some(Answer::DebugAssertionMutations(evidence)) => &evidence.unresolved,
            Some(
                Answer::Type(_)
                | Answer::Definition(_)
                | Answer::ManualPopIf(_)
                | Answer::Constant(_)
                | Answer::UnsignedOperands(_)
                | Answer::Indexing(_)
                | Answer::Expansion(_)
                | Answer::MacroStability(_)
                | Answer::StableSince(_)
                | Answer::UndefinedLayout(_)
                | Answer::AnyBorrow(_)
                | Answer::Listed(_)
                | Answer::SharedIf(_)
                | Answer::Holds(_)
                | Answer::Wildcard(_)
                | Answer::CloneEffect(_)
                | Answer::Offsets(_)
                | Answer::Spans(_)
                | Answer::IteratorArgument
                | Answer::ReceiverAdjustment(_)
                | Answer::DisplayReceiver(_)
                | Answer::EnumCast(_)
                | Answer::VolatileRecord(_)
                | Answer::DefaultMethod(_)
                | Answer::SliceBytes(_)
                | Answer::ProjectedBorrow(_)
                | Answer::WrappedPointer(_)
                | Answer::FloatClamp(_)
                | Answer::TraitMethodConflicts(_)
                | Answer::UnsafeOperations(_)
                | Answer::FloatPower(_)
                | Answer::Sizes(_)
                | Answer::MapOr(_)
                | Answer::AsciiComparison(_)
                | Answer::AsciiReceiver(_)
                | Answer::BoundedRangeIndex { .. }
                | Answer::SliceDeref(_)
                | Answer::ClonedCopyItem(_)
                | Answer::DerefMethod(_)
                | Answer::UnwrapInResult(_)
                | Answer::TryErr(_)
                | Answer::AdtTypeParameterNames(_)
                | Answer::StringReference(_)
                | Answer::BorrowedComparison(_)
                | Answer::ForgottenValue(_)
                | Answer::RecordFields(_)
                | Answer::MissingTraitMethods(_)
                | Answer::FullDrain(_)
                | Answer::IndexRefutableSlice(_)
                | Answer::FloatComparison(_)
                | Answer::FloatConstValue(_)
                | Answer::MutexAtomicType(_)
                | Answer::Unavailable(_),
            )
            | None => &[],
        }
    }
}

#[cfg(test)]
#[path = "tests/debug_assert_with_mut_call.rs"]
mod tests;
