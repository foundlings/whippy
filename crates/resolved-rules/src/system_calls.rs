//! Small shared evidence plumbing for direct standard process, I/O, and path calls.
use ra_ap_syntax::{SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Type, Want};
use whippy_levels::Lint;

pub mod io_other_error;
pub mod join_absolute_paths;
pub mod manual_main_separator_str;
pub mod path_ends_with_ext;
pub mod read_line_without_trim;
pub mod suspicious_command_arg_space;
pub mod zombie_processes;

pub fn lower<F: Fn((u32, u32)) -> bool>(
    node: &SyntaxNode,
    supports: F,
) -> impl Iterator<Item = Site> + use<F> {
    // A discarded call may return Child or be a constructor checked by another rule.
    let child = zombie_processes::lower(node);
    let other = suspicious_command_arg_space::lower(node)
        .or_else(|| read_line_without_trim::lower(node))
        .or_else(|| io_other_error::lower(node, &supports))
        .or_else(|| join_absolute_paths::lower(node))
        .or_else(|| path_ends_with_ext::lower(node))
        .or_else(|| manual_main_separator_str::lower(node, &supports));
    child.into_iter().chain(other)
}

pub struct Site {
    candidate: Candidate,
    asks: Questions,
    prove: fn(&Facts, Questions) -> bool,
}

#[derive(Clone, Copy)]
pub struct Questions {
    pub definition: Option<Ask>,
    pub receiver_type: Option<Ask>,
    pub result_type: Option<Ask>,
}

impl Site {
    pub fn new(
        lint: &'static Lint<'static>,
        range: TextRange,
        message: &'static str,
        asks: Questions,
        prove: fn(&Facts, Questions) -> bool,
    ) -> Self {
        Self {
            candidate: Candidate {
                lint,
                range,
                message,
            },
            asks,
            prove,
        }
    }

    #[must_use]
    pub fn target(&self) -> (TextRange, &'static Lint<'static>) {
        (self.candidate.range, self.candidate.lint)
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [
            self.asks.definition,
            self.asks.receiver_type,
            self.asks.result_type,
        ]
        .into_iter()
        .flatten()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        ((self.prove)(facts, self.asks)).then_some(Candidate {
            lint: self.candidate.lint,
            range: self.candidate.range,
            message: self.candidate.message,
        })
    }
}

#[must_use]
pub fn asked(range: TextRange, want: Want) -> Ask {
    crate::ask(range, want)
}

pub fn supported(supports: &impl Fn((u32, u32)) -> bool, minimum: (u32, u32)) -> bool {
    supports(minimum)
}

#[must_use]
pub fn inherent(definition: Option<&Definition>, expected_path: &str, expected_name: &str) -> bool {
    matches!(definition, Some(Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name }) if path == expected_path && name == expected_name)
}

#[must_use]
pub fn builtin_type(value: Option<&Type>, expected: &str) -> bool {
    match value {
        Some(Type::Reference(inner)) => builtin_type(Some(inner), expected),
        Some(Type::Adt {
            origin: Origin::Builtin,
            path,
            ..
        }) => path == expected,
        _ => false,
    }
}

#[must_use]
pub fn builtin_path_type(value: Option<&Type>, expected: &[&str]) -> bool {
    match value {
        Some(Type::Reference(inner)) => builtin_path_type(Some(inner), expected),
        Some(Type::Adt {
            origin: Origin::Builtin,
            path,
            ..
        }) => expected.contains(&path.as_str()),
        _ => false,
    }
}
