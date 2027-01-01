//! Flag `Debug` formatting in output macros.
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{FormattingTrait, ImplementationCheck, Want};
use whippy_levels::{Level, Lint};

use crate::format_calls::{Check, Format, question};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::use_debug",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub(crate) fn checks(call: &ast::MacroCall, name: &str, format: &Format<'_>) -> Vec<Check> {
    if !matches!(
        name,
        "print" | "println" | "eprint" | "eprintln" | "write" | "writeln"
    ) {
        return Vec::new();
    }
    let evidence = call
        .syntax()
        .ancestors()
        .find_map(ast::Impl::cast)
        .filter(|implementation| implementation.trait_().is_some())
        .map(|implementation| {
            question(
                implementation.syntax().text_range(),
                Want::TraitImplementation(ImplementationCheck::FormattingTrait(
                    FormattingTrait::Debug,
                )),
            )
        });
    format
        .template
        .placeholders
        .iter()
        .filter(|placeholder| placeholder.formatting == Some(FormattingTrait::Debug))
        .filter_map(|placeholder| {
            Some(Check {
                lint: &LINT,
                message: "use of `Debug`-based formatting",
                range: format.source(placeholder.range)?,
                evidence,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/use_debug.rs"]
mod tests;
