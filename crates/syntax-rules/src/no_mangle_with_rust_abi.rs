use crate::attribute_facts::{Attribute, Form, ImplicitRustFunction, Presence};
use ra_ap_syntax::ast;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::no_mangle_with_rust_abi",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check<'a>(
    function: &ImplicitRustFunction,
    mut attributes: impl Iterator<Item = &'a Attribute>,
) -> Option<Candidate> {
    let attr = attributes.find(|attr| attr.path == "no_mangle")?;
    use ast::AttrKind::{Inner, Outer};
    let message = match (&attr.form, &attr.presence, attr.style) {
        (Form::Word, Presence::Written, Outer) => {
            "`#[no_mangle]` set on a function with the default (`Rust`) ABI"
        },
        (Form::Word, Presence::Written, Inner) => {
            "`#![no_mangle]` set on a function with the default (`Rust`) ABI"
        },
        (Form::UnsafeWord, Presence::Written, Outer) => {
            "`#[unsafe(no_mangle)]` set on a function with the default (`Rust`) ABI"
        },
        (Form::UnsafeWord, Presence::Written, Inner) => {
            "`#![unsafe(no_mangle)]` set on a function with the default (`Rust`) ABI"
        },
        (Form::Word, Presence::Conditional(_), _) => {
            "`no_mangle` set on a function with the default (`Rust`) ABI"
        },
        (Form::UnsafeWord, Presence::Conditional(_), _) => {
            "`unsafe(no_mangle)` set on a function with the default (`Rust`) ABI"
        },
        (Form::Value(_) | Form::List(_) | Form::DocComment | Form::Condition, _, _) => {
            return None;
        },
    };
    Some(Candidate {
        lint: &LINT,
        range: function.0,
        message,
    })
}

#[cfg(test)]
#[path = "tests/no_mangle_with_rust_abi.rs"]
mod tests;
