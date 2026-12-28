use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::useless_attribute",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

const USE_EXEMPTIONS: &[&str] = &[
    "ambiguous_glob_reexports", "dead_code", "deprecated", "deprecated_in_future",
    "exported_private_dependencies", "hidden_glob_reexports", "unreachable_pub", "unused",
    "unused_braces", "unused_import_braces", "unused_imports", "redundant_imports",
    "wildcard_imports", "enum_glob_use", "redundant_pub_crate", "macro_use_imports",
    "unsafe_removed_from_name", "module_name_repetitions", "single_component_path_imports",
    "disallowed_types", "unused_trait_names",
];

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    let (name, tree) = attr.as_simple_call()?;
    if !matches!(name.as_str(), "allow" | "warn" | "deny" | "forbid" | "expect")
        || !attr.syntax().parent().is_some_and(|parent| ast::Use::can_cast(parent.kind()))
    {
        return None;
    }
    let tree = tree?;
    let source = tree.syntax().text().to_string();
    let has_exemption = source.split(',').any(|part| {
        let name = part
            .trim()
            .trim_end_matches(')')
            .rsplit("::")
            .next()
            .unwrap_or_default();
        USE_EXEMPTIONS.contains(&name)
    });
    if !has_exemption {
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
