//! Macros that are never expanded, recognised from the source alone.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};

const DERIVES: &[&str] = &[
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Eq",
    "Hash",
    "Ord",
    "PartialEq",
    "PartialOrd",
];
const ATTRIBUTES: &[&str] = &[
    "allow",
    "automatically_derived",
    "bench",
    "cfg",
    "cfg_attr",
    "cold",
    "crate_name",
    "crate_type",
    "default",
    "deny",
    "deprecated",
    "doc",
    "expect",
    "export_name",
    "feature",
    "forbid",
    "global_allocator",
    "ignore",
    "inline",
    "link",
    "link_name",
    "link_section",
    "macro_export",
    "macro_use",
    "must_use",
    "no_implicit_prelude",
    "no_main",
    "no_mangle",
    "no_std",
    "non_exhaustive",
    "panic_handler",
    "path",
    "proc_macro",
    "proc_macro_attribute",
    "proc_macro_derive",
    "recursion_limit",
    "repr",
    "should_panic",
    "target_feature",
    "test",
    "track_caller",
    "type_length_limit",
    "unsafe",
    "used",
    "warn",
    "windows_subsystem",
];
const TOOLS: &[&str] = &["clippy::", "rustfmt::", "diagnostic::", "rust_analyzer::"];

fn derives(node: &SyntaxNode) -> bool {
    use ast::HasAttrs;
    node.ancestors().filter_map(ast::Item::cast).any(|item| {
        item.attrs()
            .any(|attribute| attribute.syntax().text().to_string().contains("derive"))
    })
}

/// Each derive or attribute macro this attribute applies. A single-segment name
/// on or inside an item with a derive is taken for that derive's helper.
#[must_use]
pub fn macros(node: &SyntaxNode) -> Vec<(TextRange, String)> {
    let Some(attribute) = ast::Attr::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(meta) = attribute.meta() else {
        return Vec::new();
    };
    let text = meta.syntax().text().to_string();
    let (path, arguments) = text
        .split_once(['(', '='])
        .map_or((text.as_str(), ""), |(path, rest)| (path, rest));
    let path = path.trim();
    let range = node.text_range();
    if path == "derive" {
        return arguments
            .trim_end_matches(')')
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty() && !DERIVES.contains(name))
            .map(|name| (range, name.to_owned()))
            .collect();
    }
    if path == "cfg_attr"
        || ATTRIBUTES.contains(&path)
        || TOOLS.iter().any(|tool| path.starts_with(tool))
        || (!path.contains("::") && derives(node))
        || node.kind() != SyntaxKind::ATTR
    {
        return Vec::new();
    }
    vec![(range, path.to_owned())]
}

#[cfg(test)]
#[path = "tests/opaque.rs"]
mod tests;
