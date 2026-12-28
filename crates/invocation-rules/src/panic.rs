use crate::{Invocation, Target, standard};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::panic",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

/// Recognize direct test attributes without treating cfg(not(test)) as test code.
#[must_use]
pub fn test_scope(attr: &ra_ap_syntax::ast::Attr) -> bool {
    use ra_ap_syntax::ast::{CfgPredicate, Meta};
    if let Some(Meta::CfgMeta(cfg)) = attr.meta() {
        return matches!(cfg.cfg_predicate(), Some(CfgPredicate::CfgAtom(atom))
            if atom.eq_token().is_none() && atom.ident_token().is_some_and(|name| name.text() == "test"));
    }
    attr.simple_name().as_deref() == Some("test")
}

pub const NAMES: [&str; 3] = ["panic", "panic_2015", "panic_2021"];

#[must_use]
pub fn check(
    invocation: &Invocation,
    origin: Origin,
    path: &str,
    settings: &Settings,
    target: Target,
) -> Option<Candidate> {
    if invocation.constant
        || (target == Target::Test && settings.allow_panic_in_tests)
        || !standard(origin, path, &NAMES)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: invocation.range,
        message: "`panic` should not be present in production code",
    })
}

#[cfg(test)]
#[path = "tests/panic.rs"]
mod tests;
