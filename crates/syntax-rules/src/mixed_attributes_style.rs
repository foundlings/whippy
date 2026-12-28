use crate::attribute_facts::Attribute;
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mixed_attributes_style",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check<'a>(
    first_outer: Option<TextRange>,
    attributes: impl Iterator<Item = &'a Attribute> + Clone,
) -> Option<Candidate> {
    let range = first_outer?;
    let outer = attributes.clone();
    let shared = attributes
        .filter(|attr| attr.style.is_inner())
        .any(|inner| {
            outer
                .clone()
                .any(|attr| attr.style.is_outer() && inner.path == attr.path)
        });
    shared.then_some(Candidate {
        lint: &LINT,
        range,
        message: "item has both inner and outer attributes",
    })
}

#[cfg(test)]
#[path = "tests/mixed_attributes_style.rs"]
mod tests;
