use ra_ap_syntax::{
    AstNode, AstToken, TextRange,
    ast::{self, HasName, IsString, LiteralKind},
};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;

use crate::{
    Invocation,
    format_template::{Template, Use},
    standard,
};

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
    token: &ast::String,
    arguments: &[ast::FormatArgsArg],
) -> Option<TextRange> {
    if arguments.is_empty() {
        return None;
    }
    let names = arguments
        .iter()
        .map(|argument| argument.name().map(|name| name.text().to_string()))
        .collect::<Vec<_>>();
    let mut ranges = arguments
        .iter()
        .zip(Template::parse(token, &names)?.usage)
        .filter_map(|(argument, usage)| {
            if usage != Use::Plain {
                return None;
            }
            let ast::Expr::Literal(literal) = argument.expr()? else {
                return None;
            };
            compatible(token.is_raw(), &literal).then(|| literal.syntax().text_range())
        });
    let first = ranges.next()?;
    Some(ranges.fold(first, TextRange::cover))
}

#[cfg(test)]
#[path = "tests/print_literal.rs"]
mod tests;
