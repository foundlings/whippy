use ra_ap_syntax::{AstNode, SyntaxToken, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::useless_attribute",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

const RUST_USE_EXEMPTIONS: &[&str] = &[
    "ambiguous_glob_reexports",
    "dead_code",
    "deprecated",
    "deprecated_in_future",
    "exported_private_dependencies",
    "hidden_glob_reexports",
    "unreachable_pub",
    "unused",
    "unused_braces",
    "unused_import_braces",
    "unused_imports",
    "redundant_imports",
];

const CLIPPY_USE_EXEMPTIONS: &[&str] = &[
    "wildcard_imports",
    "enum_glob_use",
    "redundant_pub_crate",
    "macro_use_imports",
    "unsafe_removed_from_name",
    "module_name_repetitions",
    "single_component_path_imports",
    "disallowed_types",
    "unused_trait_names",
];

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    let (name, tree) = attr.as_simple_call()?;
    if !matches!(
        name.as_str(),
        "allow" | "warn" | "deny" | "forbid" | "expect"
    ) || !attr
        .syntax()
        .parent()
        .is_some_and(|parent| ast::Use::can_cast(parent.kind()))
    {
        return None;
    }
    let mut recognized = false;
    for argument in crate::attribute_arguments::split(&tree) {
        let tokens: Vec<&SyntaxToken> = argument
            .iter()
            .filter_map(|piece| piece.as_token())
            .collect();
        let parsed = match tokens.as_slice() {
            [lint] => Some((None, lint.text())),
            [namespace, separator, lint] if separator.text() == "::" => {
                Some((Some(namespace.text()), lint.text()))
            },
            [namespace, first_colon, second_colon, lint]
                if first_colon.text() == ":" && second_colon.text() == ":" =>
            {
                Some((Some(namespace.text()), lint.text()))
            },
            _ => None,
        };
        let Some((namespace, lint)) = parsed else {
            return None;
        };
        if namespace.is_some_and(|name| name != "clippy") {
            return None;
        }
        recognized = true;
        let exempt = match namespace {
            None => RUST_USE_EXEMPTIONS.contains(&lint),
            Some("clippy") => CLIPPY_USE_EXEMPTIONS.contains(&lint),
            Some(_) => true,
        };
        if exempt {
            return None;
        }
    }
    if recognized {
        return Some(Candidate {
            lint: &LINT,
            range: attr.syntax().text_range(),
            message: "useless lint attribute",
        });
    }
    None
}

#[cfg(test)]
#[path = "tests/useless_attribute.rs"]
mod tests;
