use ra_ap_syntax::{
    AstNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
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

pub struct ByValue {
    pub range: ra_ap_syntax::TextRange,
    message: &'static str,
}

impl ByValue {
    #[must_use]
    pub fn lower(function: &ast::Fn, context: Context) -> Option<Self> {
        if !matches!(
            context,
            Context::Trait | Context::Inherent(Ownership::Unknown)
        ) {
            return None;
        }
        let parameter = function.param_list()?.self_param()?;
        if receiver(&parameter)? != Receiver::Value {
            return None;
        }
        let name = function.name()?;
        let name = name.text();
        let message = if starts(name, "as_") {
            "methods called `as_*` usually take `self` by reference or `self` by mutable reference"
        } else if starts(name, "is_") {
            "methods called `is_*` usually take `self` by mutable reference or `self` by reference or no `self`"
        } else if matches!(context, Context::Inherent(_))
            && starts(name, "to_")
            && name != "to_mut"
            && !name.ends_with("_mut")
        {
            "methods with the following characteristics: (`to_*` and `self` type is not `Copy`) usually take `self` by reference"
        } else {
            return None;
        };
        Some(Self {
            range: parameter.syntax().text_range(),
            message,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::CopyValue,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Ask { span, want } = self.question();
        (facts.answer(span, want) == Some(&Answer::Holds(false))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: self.message,
        })
    }
}

fn starts(name: &str, prefix: &str) -> bool {
    name.starts_with(prefix) && name != prefix
}

#[cfg(test)]
#[path = "tests/wrong_self_convention.rs"]
mod tests;
