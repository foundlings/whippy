//! Lints decided by which macro is invoked.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::{Ask, Definition, Facts, Origin, Span, Want};

pub mod disallowed_macros;
pub mod opaque;
pub mod panic;
pub mod print_stderr;
pub mod print_stdout;

/// A macro invocation written in the source.
pub struct Invocation {
    pub range: TextRange,
    /// Inside a `const` context, where Clippy ignores panics and unwraps.
    pub constant: bool,
    /// The caller's tokens name a method the unwrap rules look for.
    pub mentions_unwrap: bool,
}

pub(crate) fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

fn constant(node: &SyntaxNode) -> bool {
    node.ancestors().any(|parent| {
        matches!(
            parent.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || matches!(parent.kind(), SyntaxKind::FN | SyntaxKind::BLOCK_EXPR)
            && parent
                .children_with_tokens()
                .any(|token| token.kind() == SyntaxKind::CONST_KW)
    })
}

impl Invocation {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MacroCall::cast(node.clone())?;
        let tokens = call
            .token_tree()
            .into_iter()
            .flat_map(|tree| tree.syntax().descendants_with_tokens())
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|token| !token.kind().is_trivia())
            .collect::<Vec<_>>();
        let mentions_unwrap = tokens.iter().any(|token| {
            matches!(
                token.text(),
                "unwrap" | "expect" | "unwrap_err" | "expect_err"
            )
        });
        Some(Self {
            range: node.text_range(),
            constant: constant(node),
            mentions_unwrap,
        })
    }

    /// Resolving the name is enough unless a rule looks inside the expansion.
    #[must_use]
    pub fn ask(&self, inside: bool) -> Ask {
        Ask {
            span: span(self.range),
            want: if inside {
                Want::Expansion
            } else {
                Want::Definition
            },
        }
    }

    /// These built-ins cannot introduce a call to a user function whose
    /// name is absent from the input. The caller must exclude nested macros.
    #[must_use]
    pub fn uses_written_names(&self, facts: &Facts) -> bool {
        self.named(facts).is_some_and(|(origin, path)| {
            standard(origin, path, &print_stdout::NAMES)
                || standard(origin, path, &print_stderr::NAMES)
                || standard(origin, path, &panic::NAMES)
        })
    }

    /// The macro this invocation itself names.
    #[must_use]
    pub fn named<'a>(&self, facts: &'a Facts) -> Option<(Origin, &'a str)> {
        let definition = facts.definition(span(self.range)).or_else(|| {
            facts
                .expansion(span(self.range))?
                .sites
                .first()
                .map(|site| &site.definition)
        })?;
        let Definition::Macro { origin, path, .. } = definition else {
            return None;
        };
        Some((*origin, path))
    }
}

/// Whether a resolved macro is one of the standard library's with this name.
pub(crate) fn standard(origin: Origin, path: &str, names: &[&str]) -> bool {
    origin == Origin::Builtin
        && path.split_once("::").is_some_and(|(library, rest)| {
            matches!(library, "std" | "core")
                && rest
                    .rsplit("::")
                    .next()
                    .is_some_and(|name| names.contains(&name))
        })
}

/// Which compilation the invocation is checked in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Normal,
    /// A test scope or a module with unknown enclosing attributes.
    Test,
    /// Ordinary code in a test compilation.
    Harness,
    /// A build script talks to Cargo through standard output.
    BuildScript,
}

/// The macro names whose invocation the enabled lints report.
#[must_use]
pub fn invoked_targets(enabled: impl Fn(&whippy_levels::Lint<'_>) -> bool) -> Vec<&'static str> {
    [
        (&panic::LINT, panic::NAMES.as_slice()),
        (&print_stdout::LINT, print_stdout::NAMES.as_slice()),
        (&print_stderr::LINT, print_stderr::NAMES.as_slice()),
    ]
    .into_iter()
    .filter(|(lint, _)| enabled(lint))
    .flat_map(|(_, names)| names.iter().copied())
    .collect()
}

/// The lints that read only the macro an invocation names.
#[must_use]
pub fn direct(
    invocation: &Invocation,
    facts: &Facts,
    settings: &Settings,
    target: Target,
) -> Vec<Candidate> {
    let Some((origin, path)) = invocation.named(facts) else {
        return Vec::new();
    };
    [
        panic::check(invocation, origin, path, settings, target),
        print_stdout::check(invocation, origin, path, settings, target),
        print_stderr::check(invocation, origin, path, settings, target),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[cfg(test)]
pub(crate) fn example(constant: bool) -> Invocation {
    Invocation {
        range: TextRange::new(1.into(), 9.into()),
        constant,
        mentions_unwrap: false,
    }
}
