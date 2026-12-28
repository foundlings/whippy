use std::collections::BTreeSet;
use crate::attribute_facts::{Attribute, Form};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::duplicated_attributes",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Entry<'a> {
    Word,
    UnsafeWord,
    Value(&'a [String]),
    Argument(&'a [String]),
}

pub fn check<'a>(attributes: impl Iterator<Item = &'a Attribute>, candidates: &mut Vec<Candidate>) {
    let mut seen = BTreeSet::new();
    for attribute in attributes {
        let path = attribute.path.as_str();
        if matches!(path, "bench" | "derive" | "doc" | "test") || path.starts_with("rustc_") {
            continue;
        }
        let mut register = |entry, range| {
            if !seen.insert((path, entry)) {
                candidates.push(Candidate {
                    lint: &LINT,
                    range,
                    message: "duplicated attribute",
                });
            }
        };
        match &attribute.form {
            Form::DocComment | Form::Condition => {},
            Form::Word => register(Entry::Word, attribute.range),
            Form::UnsafeWord => register(Entry::UnsafeWord, attribute.range),
            Form::Value(tokens) => register(Entry::Value(tokens), attribute.range),
            Form::List(arguments) => {
                for argument in arguments {
                    if !argument
                        .tokens
                        .first()
                        .is_some_and(|token| token == "reason")
                    {
                        register(Entry::Argument(&argument.tokens), argument.range);
                    }
                }
            },
        }
    }
}

#[cfg(test)]
#[path = "tests/duplicated_attributes.rs"]
mod tests;
