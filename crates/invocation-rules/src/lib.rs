//! Lints decided by which macro is invoked.
use ra_ap_syntax::{AstNode, Edition, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::{Ask, Definition, Facts, Origin, Span, Want};

pub mod assertions_on_constants;
pub mod bool_assert_comparison;
pub mod disallowed_macros;
pub mod dbg_macro;
pub mod explicit_write;
pub mod pointer_format;
pub mod function_item_references;
mod format_calls;
mod format_wrappers;
pub use format_wrappers::FormatWrappers;
pub mod format_in_format_args;
pub mod named_arguments_used_positionally;
pub mod manual_assert_eq;
mod format_template;
pub mod opaque;
mod output_format;
pub mod panic;
pub mod print_literal;
pub mod print_stderr;
pub mod print_stdout;
pub mod print_with_newline;
pub mod print_in_format_impl;
pub mod println_empty_string;
pub mod use_debug;
pub mod recursive_format_impl;
pub mod to_string_in_format_args;
pub mod unimplemented;
pub mod unreachable;
pub mod missing_assert_message;
pub mod todo;
pub mod uninlined_format_args;
pub mod unnecessary_debug_formatting;
pub mod unnecessary_trailing_comma;
pub mod useless_borrows_in_formatting;
pub mod unused_format_specs;
pub mod useless_concat;
pub mod forward_format;
pub mod useless_format;
pub mod write_literal;
pub mod write_with_newline;
pub mod writeln_empty_string;

/// A macro invocation written in the source.
pub struct Invocation {
    pub range: TextRange,
    /// Inside a `const` context, where Clippy ignores panics and unwraps.
    pub constant: bool,
    /// The nearest const context relevant to runtime reachability.
    pub const_context: InvocationConstContext,
    /// The caller's tokens name a method the unwrap rules look for.
    pub mentions_unwrap: bool,
    /// The caller's tokens contain a map and a supported fallback name.
    pub mentions_map_fallback: bool,
    pub written_matches: bool,
    output: Option<Box<output_format::Output>>,
    written: Option<format_calls::Written>,
    pub(crate) assertion_arity: Option<usize>,
    trailing_comma: Option<TextRange>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvocationConstContext {
    Runtime,
    RuntimeConstFn,
    Always,
}

pub(crate) fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

fn const_context(node: &SyntaxNode) -> (bool, InvocationConstContext) {
    let mut constant = false;
    let mut context = InvocationConstContext::Runtime;
    let mut context_decided = false;
    for parent in node.ancestors() {
        let always_constant = matches!(
            parent.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || parent.kind() == SyntaxKind::BLOCK_EXPR
            && parent
                .children_with_tokens()
                .any(|token| token.kind() == SyntaxKind::CONST_KW);
        let function = parent.kind() == SyntaxKind::FN;
        let const_function = function
            && parent
                .children_with_tokens()
                .any(|token| token.kind() == SyntaxKind::CONST_KW);
        constant |= always_constant || const_function;
        if !context_decided && (always_constant || function) {
            context = if always_constant {
                InvocationConstContext::Always
            } else if const_function {
                InvocationConstContext::RuntimeConstFn
            } else {
                InvocationConstContext::Runtime
            };
            context_decided = true;
        }
    }
    (constant, context)
}

pub(crate) fn constant(node: &SyntaxNode) -> bool {
    const_context(node).0
}

impl Invocation {
    #[must_use]
    pub fn lower(node: &SyntaxNode, edition: Edition) -> Option<Self> {
        Self::lower_with_arguments(
            node,
            edition,
            &FormatWrappers::default(),
            |_, _| {},
            |_, _| {},
        )
    }

    /// Visit written comparison operands while the shared argument parse is alive.
    pub fn lower_with_arguments(
        node: &SyntaxNode,
        edition: Edition,
        wrappers: &FormatWrappers,
        mut visit: impl FnMut(ast::Expr, &dyn Fn(TextRange) -> Option<TextRange>),
        mut printed: impl FnMut(ast::Expr, &dyn Fn(TextRange) -> Option<TextRange>),
    ) -> Option<Self> {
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
        let parsed = std::cell::OnceCell::new();
        let parse = || {
            parsed
                .get_or_init(|| output_format::parse_arguments(&call.token_tree()?, edition))
                .as_ref()
        };
        if tokens.iter().any(|token| token.text() == "as")
            && call
                .path()
                .and_then(|path| path.segment()?.name_ref())
                .is_some_and(|name| name.text() == "assert")
            && let Some(parsed) = parse()
            && let Some(condition) = parsed.arguments.template()
        {
            visit(condition, &|range| {
                format_template::translated(range, parsed.prefix, parsed.start)
            });
        }
        if call
            .path()
            .and_then(|path| path.segment()?.name_ref())
            .is_some_and(|name| name.text() == "assert_eq")
            && let Some(parsed) = parse()
            && let Some(left) = parsed.arguments.template()
            && let Some(right) = parsed.arguments.args().next().and_then(|arg| arg.expr())
        {
            let source = |range| format_template::translated(range, parsed.prefix, parsed.start);
            visit(left, &source);
            visit(right, &source);
        }
        let printer = call.path().and_then(|path| path.segment()?.name_ref());
        let empty_string = printer
            .as_ref()
            .is_some_and(|name| name.text() == "println")
            && tokens.iter().any(|token| token.text() == "\"\"");
        let debug = printer.is_some_and(|name| {
            matches!(&*name.text(), "print" | "println" | "eprint" | "eprintln")
        }) && tokens.iter().any(|token| token.text() == "dbg");
        let (constant, const_context) = const_context(node);
        if (empty_string || debug)
            && let Some(parsed) = parse()
        {
            let source = |range| format_template::translated(range, parsed.prefix, parsed.start);
            for expr in parsed.arguments.args().filter_map(|arg| arg.expr()) {
                printed(expr, &source);
            }
        }
        Some(Self {
            range: node.text_range(),
            constant,
            const_context,
            mentions_unwrap,
            mentions_map_fallback: tokens.iter().any(|token| token.text() == "map")
                && tokens.iter().any(|token| {
                    matches!(
                        token.text(),
                        "unwrap_or" | "unwrap_or_else" | "unwrap_or_default"
                    )
                }),
            written_matches: call
                .path()
                .and_then(|path| path.segment())
                .and_then(|segment| segment.name_ref())
                .is_some_and(|name| name.text() == "matches"),
            assertion_arity: call
                .path()
                .and_then(|path| path.segment()?.name_ref())
                .filter(|name| missing_assert_message::NAMES.contains(&name.text()))
                .and_then(|_| parse())
                .and_then(|parsed| {
                    parsed
                        .arguments
                        .template()
                        .map(|_| 1 + parsed.arguments.args().count())
                }),
            output: output_format::Output::lower(&call, parse),
            written: format_calls::Written::lower(&call, edition, wrappers, parse),
            trailing_comma: unnecessary_trailing_comma::lower(&call),
        })
    }

    /// Check the enclosing Rust version only for version-sensitive candidates.
    pub fn apply_msrv(&mut self, supports: impl Fn((u32, u32)) -> bool) {
        if let Some(written) = &mut self.written {
            written.checks.retain(|check| {
                check.lint.name != uninlined_format_args::LINT.name || supports((1, 58))
            });
        }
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

    #[must_use]
    pub fn standard_matches(&self, facts: &Facts) -> bool {
        self.written_matches
            && self
                .named(facts)
                .is_some_and(|(origin, path)| standard(origin, path, &["matches"]))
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
        (&unimplemented::LINT, unimplemented::NAMES.as_slice()),
        (&unreachable::LINT, unreachable::NAMES.as_slice()),
        (
            &missing_assert_message::LINT,
            missing_assert_message::NAMES.as_slice(),
        ),
        (&todo::LINT, todo::NAMES.as_slice()),
        (&dbg_macro::LINT, dbg_macro::NAMES.as_slice()),
        (&print_stdout::LINT, print_stdout::NAMES.as_slice()),
        (&print_stderr::LINT, print_stderr::NAMES.as_slice()),
    ]
    .into_iter()
    .filter(|(lint, _)| enabled(lint))
    .flat_map(|(_, names)| names.iter().copied())
    .collect()
}

/// Names whose resolution can confirm a warning about written format arguments.
pub fn format_targets(
    invocation: &Invocation,
    enabled: impl Fn(&whippy_levels::Lint<'_>) -> bool,
) -> impl Iterator<Item = &str> {
    let written = invocation
        .written
        .as_ref()
        .filter(|call| call.checks.iter().any(|check| enabled(check.lint)))
        .map(|call| call.wrapper.as_deref().unwrap_or(call.name));
    [
        (
            println_empty_string::applies(invocation),
            &println_empty_string::LINT,
            println_empty_string::NAMES,
        ),
        (
            writeln_empty_string::applies(invocation),
            &writeln_empty_string::LINT,
            writeln_empty_string::NAMES,
        ),
        (
            print_with_newline::applies(invocation),
            &print_with_newline::LINT,
            print_with_newline::NAMES,
        ),
        (
            write_with_newline::applies(invocation),
            &write_with_newline::LINT,
            write_with_newline::NAMES,
        ),
        (
            print_literal::applies(invocation),
            &print_literal::LINT,
            print_literal::NAMES,
        ),
        (
            write_literal::applies(invocation),
            &write_literal::LINT,
            write_literal::NAMES,
        ),
        (
            invocation.trailing_comma.is_some(),
            &unnecessary_trailing_comma::LINT,
            &["println"],
        ),
    ]
    .into_iter()
    .filter(move |(applies, lint, _)| *applies && enabled(lint))
    .flat_map(|(_, _, names)| names.iter().copied())
    .chain(written)
}

impl Invocation {
    pub fn manual_assert_edits(&self, range: TextRange) -> Option<&crate::manual_assert_eq::Edits> {
        self.written.as_ref()?.manual_assert_edits(range)
    }

    pub fn format_questions(
        &self,
        enabled: impl Fn(TextRange, &whippy_levels::Lint<'_>) -> bool,
    ) -> impl Iterator<Item = Ask> {
        self.written
            .iter()
            .flat_map(|call| &call.checks)
            .filter(move |check| enabled(check.range, check.lint))
            .filter_map(|check| check.evidence)
    }
}

/// Lint a resolved macro invocation and its written arguments.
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
        unimplemented::check(invocation, origin, path),
        unreachable::check(invocation, origin, path),
        missing_assert_message::check(invocation, origin, path, target),
        todo::check(invocation, origin, path),
        dbg_macro::check(invocation, origin, path, settings, target),
        print_stdout::check(invocation, origin, path, settings, target),
        print_stderr::check(invocation, origin, path, settings, target),
        println_empty_string::check(invocation, origin, path),
        writeln_empty_string::check(invocation, origin, path),
        print_with_newline::check(invocation, origin, path),
        write_with_newline::check(invocation, origin, path),
        print_literal::check(invocation, origin, path),
        write_literal::check(invocation, origin, path),
        unnecessary_trailing_comma::check(invocation.trailing_comma, origin, path),
    ]
    .into_iter()
    .flatten()
    .chain(
        invocation
            .written
            .iter()
            .flat_map(|call| call.findings(origin, path, facts)),
    )
    .collect()
}

#[cfg(test)]
pub(crate) fn example(constant: bool) -> Invocation {
    Invocation {
        range: TextRange::new(1.into(), 9.into()),
        constant,
        const_context: if constant {
            InvocationConstContext::Always
        } else {
            InvocationConstContext::Runtime
        },
        mentions_unwrap: false,
        mentions_map_fallback: false,
        written_matches: false,
        output: None,
        written: None,
        assertion_arity: None,
        trailing_comma: None,
    }
}

#[cfg(test)]
pub(crate) fn written(text: &str) -> Option<Invocation> {
    written_in_edition(text, Edition::CURRENT)
}

#[cfg(test)]
pub(crate) fn written_source(text: &str) -> Vec<Invocation> {
    let parsed = ast::SourceFile::parse(text, Edition::CURRENT);
    assert!(parsed.errors().is_empty());
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Invocation::lower(&node, Edition::CURRENT))
        .collect()
}

#[cfg(test)]
pub(crate) fn written_in_edition(text: &str, edition: Edition) -> Option<Invocation> {
    let parsed = ast::Expr::parse(text, edition);
    assert!(parsed.errors().is_empty());
    let ast::Expr::MacroExpr(expression) = parsed.tree() else {
        return None;
    };
    Invocation::lower(expression.macro_call()?.syntax(), edition)
}
