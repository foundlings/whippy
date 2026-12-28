use ra_ap_syntax::{AstNode, ast, ast::HasName};
use whippy_evidence::{ImplementationCheck, Want};

use crate::format_calls::{Check, question};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::print_in_format_impl",
    groups: &["clippy::default", "clippy::suspicious"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn check(call: &ast::MacroCall, name: &str) -> Option<Check> {
    if !matches!(name, "print" | "println" | "eprint" | "eprintln") {
        return None;
    }
    let function = call.syntax().ancestors().find_map(ast::Fn::cast)?;
    if function.name()?.text() != "fmt" {
        return None;
    }
    let implementation = function.syntax().ancestors().find_map(ast::Impl::cast)?;
    let trait_name = implementation
        .trait_()?
        .syntax()
        .text()
        .to_string();
    let formatting_trait = match trait_name.rsplit("::").next()? {
        "Display" => whippy_evidence::FormattingTrait::Display,
        "Debug" => whippy_evidence::FormattingTrait::Debug,
        _ => return None,
    };
    Some(Check {
        lint: &LINT,
        message: "use of a printing macro in a formatting implementation",
        range: call.syntax().text_range(),
        evidence: Some(question(
            implementation.syntax().text_range(),
            Want::TraitImplementation(ImplementationCheck::FormattingTrait(formatting_trait)),
        )),
    })
}

#[cfg(test)]
#[path = "tests/print_in_format_impl.rs"]
mod tests;
