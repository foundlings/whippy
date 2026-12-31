use ra_ap_syntax::{
    AstNode, SyntaxToken,
    ast::{self, HasAttrs},
};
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
    if !lint_level(&name) {
        return None;
    }
    let parent = attr.syntax().parent()?;
    let import = ast::Use::can_cast(parent.kind());
    let external = ast::ExternCrate::cast(parent.clone());
    if !import && external.is_none() {
        return None;
    }
    let skip_unused_imports = external.as_ref().is_some_and(|item| {
        item.attrs()
            .any(|attribute| attribute.simple_name().as_deref() == Some("macro_use"))
    });
    if lint_list_exemptions(&tree, import, skip_unused_imports) != Some(false) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: attr.syntax().text_range(),
        message: "useless lint attribute",
    })
}

#[must_use]
pub fn check_active<'a>(
    kind: crate::attribute_facts::OwnerKind,
    attributes: impl Iterator<Item = &'a crate::attribute_facts::Attribute>,
) -> Vec<Candidate> {
    if kind != crate::attribute_facts::OwnerKind::ExternCrate {
        return Vec::new();
    }
    let attributes: Vec<_> = attributes.collect();
    let skip_unused_imports = attributes
        .iter()
        .any(|attribute| attribute.path == "macro_use");
    attributes
        .iter()
        .filter_map(|attribute| {
            if !matches!(
                attribute.presence,
                crate::attribute_facts::Presence::Conditional(_)
            ) || !lint_level(&attribute.path)
            {
                return None;
            }
            let crate::attribute_facts::Form::List(arguments) = &attribute.form else {
                return None;
            };
            let mut recognized = false;
            for argument in arguments {
                let (namespace, lint) = match argument.tokens.as_slice() {
                    [lint] => (None, lint.as_str()),
                    [namespace, separator, lint] if separator == "::" => {
                        (Some(namespace.as_str()), lint.as_str())
                    },
                    [namespace, first, second, lint] if first == ":" && second == ":" => {
                        (Some(namespace.as_str()), lint.as_str())
                    },
                    _ => return None,
                };
                recognized = true;
                if namespace.is_none()
                    && (lint == "unused_extern_crates"
                        || (skip_unused_imports && lint == "unused_imports"))
                {
                    return None;
                }
            }
            recognized.then_some(Candidate {
                lint: &LINT,
                range: attribute.source,
                message: "useless lint attribute",
            })
        })
        .collect()
}

fn lint_level(name: &str) -> bool {
    matches!(name, "allow" | "warn" | "deny" | "forbid" | "expect")
}

fn lint_list_exemptions(
    tree: &ast::TokenTree,
    import: bool,
    skip_unused_imports: bool,
) -> Option<bool> {
    let mut recognized = false;
    for argument in crate::attribute_arguments::split(tree) {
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
        let (namespace, lint) = parsed?;
        if namespace.is_some_and(|name| name != "clippy") {
            return None;
        }
        recognized = true;
        let exempt = if import {
            match namespace {
                None => RUST_USE_EXEMPTIONS.contains(&lint),
                Some("clippy") => CLIPPY_USE_EXEMPTIONS.contains(&lint),
                Some(_) => true,
            }
        } else {
            namespace.is_none()
                && (lint == "unused_extern_crates"
                    || (skip_unused_imports && lint == "unused_imports"))
        };
        if exempt {
            return Some(true);
        }
    }
    recognized.then_some(false)
}

#[cfg(test)]
#[path = "tests/useless_attribute.rs"]
mod tests;
