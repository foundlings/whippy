use ra_ap_syntax::{
    AstNode, AstToken, TextRange,
    ast::{self, HasName, IsString, LiteralKind},
};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;

use crate::{Invocation, standard};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::print_literal",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) const NAMES: &[&str] = &["print", "println", "eprint", "eprintln"];

pub(crate) fn applies(invocation: &Invocation) -> bool {
    invocation
        .output
        .as_ref()
        .is_some_and(|output| output.literals.is_some())
}

pub(crate) fn check(invocation: &Invocation, origin: Origin, path: &str) -> Option<Candidate> {
    let range = invocation.output.as_ref()?.literals?;
    standard(origin, path, NAMES).then_some(Candidate {
        lint: &LINT,
        range,
        message: "literal with an empty format string",
    })
}

#[derive(Default)]
enum Use {
    #[default]
    Unused,
    Plain,
    Other,
}

fn position(index: &str, names: &[Option<String>]) -> Option<usize> {
    if !index.is_empty() && index.bytes().all(|byte| byte.is_ascii_digit()) {
        let index = index.bytes().try_fold(0usize, |position, digit| {
            position
                .checked_mul(10)?
                .checked_add(usize::from(digit.checked_sub(b'0')?))
        })?;
        return (index < names.len()).then_some(index);
    }
    names.iter().position(|name| name.as_deref() == Some(index))
}

/// Record exactly one unformatted use. Repeated and formatted arguments stay in the call.
fn used(slot: &mut Use, plain: bool) {
    *slot = match (&*slot, plain) {
        (Use::Unused, true) => Use::Plain,
        _ => Use::Other,
    };
}

fn uses(format: &str, names: &[Option<String>]) -> Option<Vec<Use>> {
    let mut usage = names.iter().map(|_| Use::Unused).collect::<Vec<_>>();
    let mut implicit = 0usize;
    let mut text = format;
    while let Some(brace) = text.find(['{', '}']) {
        let suffix = text.get(brace..)?;
        if let Some(rest) = suffix
            .strip_prefix("{{")
            .or_else(|| suffix.strip_prefix("}}"))
        {
            text = rest;
            continue;
        }
        let (field, rest) = suffix.strip_prefix('{')?.split_once('}')?;
        let (index, spec) = field.split_once(':').unwrap_or((field, ""));
        let index = index.trim_end();
        let spec = spec.trim_end();
        if field.contains('{') {
            return None;
        }
        if spec.contains(".*") {
            used(usage.get_mut(implicit)?, false);
            implicit = implicit.checked_add(1)?;
        }
        for (parameter, _) in spec.match_indices('$') {
            let before = spec.get(..parameter)?;
            let name = before
                .rsplit(|character: char| !(character.is_alphanumeric() || character == '_'))
                .next()?;
            if let Some(slot) = position(name, names).and_then(|position| usage.get_mut(position)) {
                used(slot, false);
            }
        }
        if index.is_empty() {
            used(usage.get_mut(implicit)?, spec.is_empty());
            implicit = implicit.checked_add(1)?;
        } else if let Some(slot) =
            position(index, names).and_then(|position| usage.get_mut(position))
        {
            used(slot, spec.is_empty());
        } else if index.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        text = rest;
    }
    Some(usage)
}

fn raw_compatible(source: &str, character: bool) -> bool {
    let mut characters = source.chars();
    while let Some(next) = characters.next() {
        if next == '\\'
            && !match characters.next() {
                Some('"' | '\\') => true,
                Some('\'') => character,
                _ => false,
            }
        {
            return false;
        }
    }
    true
}

fn compatible(raw_format: bool, literal: &ast::Literal) -> bool {
    match literal.kind() {
        LiteralKind::Bool(_) => true,
        LiteralKind::String(token) => {
            !raw_format || token.is_raw() || raw_compatible(token.text_without_quotes(), false)
        },
        LiteralKind::Char(token) => {
            !raw_format
                || token
                    .text()
                    .strip_prefix('\'')
                    .and_then(|text| text.strip_suffix('\''))
                    .is_some_and(|source| raw_compatible(source, true))
        },
        LiteralKind::ByteString(_)
        | LiteralKind::CString(_)
        | LiteralKind::IntNumber(_)
        | LiteralKind::FloatNumber(_)
        | LiteralKind::Byte(_) => false,
    }
}

pub(crate) fn arguments(
    text: &str,
    raw_format: bool,
    arguments: &ast::FormatArgsExpr,
) -> Option<TextRange> {
    if !text.contains('{') || arguments.args().next().is_none() {
        return None;
    }

    let names = arguments
        .args()
        .map(|argument| argument.name().map(|name| name.text().to_string()))
        .collect::<Vec<_>>();
    let mut ranges = arguments
        .args()
        .zip(uses(text, &names)?)
        .filter_map(|(argument, usage)| {
            if !matches!(usage, Use::Plain) {
                return None;
            }
            let ast::Expr::Literal(literal) = argument.expr()? else {
                return None;
            };
            compatible(raw_format, &literal).then(|| literal.syntax().text_range())
        });
    let first = ranges.next()?;
    Some(ranges.fold(first, TextRange::cover))
}

#[cfg(test)]
#[path = "tests/print_literal.rs"]
mod tests;
