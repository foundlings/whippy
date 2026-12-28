use crate::{Reference, written_msrv::Msrv};
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_evidence::{Definition, Facts, Origin, Owner};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::incompatible_msrv",
    groups: &["clippy::suspicious", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

const IS_NONE_OR: (u32, u32) = (1, 82);

#[must_use]
pub fn check(reference: &Reference, facts: &Facts, configured: Option<&str>) -> Option<Candidate> {
    if reference.kind != crate::Kind::Method || reference.name != "is_none_or" {
        return None;
    }
    if !matches!(
        facts.definition(reference.asked),
        Some(Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Builtin,
                path,
            },
            name,
        }) if path == "option::Option" && name == "is_none_or"
    ) {
        return None;
    }
    let supported = match reference.local_msrv? {
        Msrv::Explicit(major, minor) => (major, minor) >= IS_NONE_OR,
        Msrv::Unspecified => match configured {
            Some(value) => crate::written_msrv::parse(value)
                .is_some_and(|version| version >= IS_NONE_OR),
            None => return None,
        },
    };
    if supported {
        return None;
    }
    let end = reference.range.start() + ra_ap_syntax::TextSize::of("is_none_or");
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(reference.range.start(), end),
        message: "this item is stable since Rust 1.82, but the configured MSRV is older",
    })
}

#[cfg(test)]
#[path = "tests/incompatible_msrv.rs"]
mod tests;
