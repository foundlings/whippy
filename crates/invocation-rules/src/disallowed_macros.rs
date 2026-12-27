use crate::{Invocation, span};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::{Definition, Facts, Location, Written};
use ra_ap_syntax::TextRange;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::disallowed_macros",
    groups: &["clippy::style", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

/// A configured path names a macro by its full path, or by crate and name,
/// which is where `macro_rules` exports live.
fn matches(configured: &str, path: &str) -> bool {
    if configured == path {
        return true;
    }
    let mut wanted = configured.split("::");
    let (Some(library), Some(name), None) = (wanted.next(), wanted.next(), wanted.next()) else {
        return false;
    };
    path.split_once("::")
        .is_some_and(|(found, rest)| found == library && rest.rsplit("::").next() == Some(name))
}

fn disallowed(definition: &Definition, settings: &Settings) -> bool {
    let Definition::Macro { path, listed, .. } = definition else {
        return false;
    };
    settings.disallowed_macros.iter().any(|restriction| {
        listed.as_ref() == Some(&restriction.path) || matches(&restriction.path, path)
    })
}

fn candidate(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "use of a disallowed macro",
    }
}

/// Reports at sites the caller wrote; a macro definition's own are not placed.
#[must_use]
pub fn check(invocation: &Invocation, facts: &Facts, settings: &Settings) -> Vec<Candidate> {
    let Some(expansion) = facts.expansion(span(invocation.range)) else {
        return facts
            .definition(span(invocation.range))
            .filter(|definition| disallowed(definition, settings))
            .map(|_| candidate(invocation.range))
            .into_iter()
            .collect();
    };
    expansion
        .sites
        .iter()
        .filter(|site| site.written == Written::Caller && disallowed(&site.definition, settings))
        .map(|site| candidate(TextRange::new(site.at.start.into(), site.at.end.into())))
        .collect()
}

/// Invocations a macro definition wrote, each with the place that wrote it.
#[must_use]
pub fn in_definitions(
    invocation: &Invocation,
    facts: &Facts,
    settings: &Settings,
) -> Vec<(Candidate, Location)> {
    facts
        .expansion(span(invocation.range))
        .into_iter()
        .flat_map(|expansion| &expansion.sites)
        .filter(|site| site.written == Written::Macro && disallowed(&site.definition, settings))
        .filter_map(|site| Some((candidate(invocation.range), site.defined_at.clone()?)))
        .collect()
}

#[cfg(test)]
#[path = "tests/disallowed_macros.rs"]
mod tests;
