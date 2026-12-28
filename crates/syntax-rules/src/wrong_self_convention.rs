use ra_ap_syntax::{
    AstNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::method_signature::{Receiver, receiver};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::wrong_self_convention",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ownership {
    Copy,
    NonCopy,
    Unknown,
}

#[derive(Clone, Copy)]
pub enum Context {
    Inherent(Ownership),
    Trait,
    Exported,
}

#[must_use]
pub fn check(function: &ast::Fn, context: Context) -> Option<Candidate> {
    let ownership = match context {
        Context::Inherent(ownership) => ownership,
        Context::Trait => Ownership::Unknown,
        Context::Exported => return None,
    };
    let name = function.name()?;
    let name = name.text();
    let parameter = function.param_list()?.self_param()?;
    let actual = receiver(&parameter)?;
    let borrowed_or_copy =
        actual == Receiver::Shared || actual == Receiver::Value && ownership != Ownership::NonCopy;
    let mutable = actual == Receiver::Mutable;
    let message = if name == "new" || starts(name, "from_") {
        "this method name usually takes no `self`"
    } else if starts(name, "into_") && actual != Receiver::Value {
        "this method name usually takes `self` by value"
    } else if (starts(name, "as_") || starts(name, "is_")) && !borrowed_or_copy && !mutable {
        "this method name usually takes `self` by reference"
    } else if (name == "to_mut" || starts(name, "to_") && name.ends_with("_mut")) && !mutable {
        "this method name usually takes `self` by mutable reference"
    } else if starts(name, "to_")
        && !name.ends_with("_mut")
        && matches!(context, Context::Inherent(_))
    {
        match (ownership, actual) {
            (Ownership::Copy, Receiver::Shared | Receiver::Mutable) => {
                "this method name usually takes `self` by value for a `Copy` type"
            },
            (Ownership::NonCopy, Receiver::Value | Receiver::Mutable) => {
                "this method name usually takes `self` by reference for a non-`Copy` type"
            },
            (Ownership::Unknown, Receiver::Mutable) => {
                "this method name usually takes `self` by shared reference or by value"
            },
            (Ownership::Unknown, Receiver::Value | Receiver::Shared)
            | (Ownership::Copy, Receiver::Value)
            | (Ownership::NonCopy, Receiver::Shared) => return None,
        }
    } else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range: parameter.syntax().text_range(),
        message,
    })
}

fn starts(name: &str, prefix: &str) -> bool {
    name.starts_with(prefix) && name != prefix
}

#[cfg(test)]
#[path = "tests/wrong_self_convention.rs"]
mod tests;
