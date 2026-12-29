use std::collections::BTreeMap;

use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::duplicate_mod",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

/// Find repeated direct `#[path]` module values in one written item list.
pub fn check(list: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    let mut modules = BTreeMap::<String, Vec<TextRange>>::new();
    for module in list.children().filter_map(ast::Module::cast) {
        if module.item_list().is_some() || has_conditional_attribute(&module) {
            continue;
        }
        let Some(path) = module
            .syntax()
            .children()
            .filter_map(ast::Attr::cast)
            .find_map(|attr| module_path(&attr))
        else {
            continue;
        };
        let range = module.syntax().text_range();
        modules.entry(path).or_default().push(range);
    }
    for spans in modules.values().filter(|spans| spans.len() > 1) {
        for range in spans {
            candidates.push(Candidate {
                lint: &LINT,
                range: *range,
                message: "file is loaded as a module multiple times",
            });
        }
    }
}

fn has_conditional_attribute(module: &ast::Module) -> bool {
    module
        .syntax()
        .children()
        .filter_map(ast::Attr::cast)
        .any(|attr| {
            let Some(meta) = attr.meta() else {
                return false;
            };
            matches!(meta.simple_name().as_deref(), Some("cfg" | "cfg_attr"))
        })
}

fn module_path(attr: &ast::Attr) -> Option<String> {
    let source = attr.syntax().text().to_string();
    if !source.starts_with("#[path") {
        return None;
    }
    let mut parts = source.split('"');
    let _prefix = parts.next()?;
    let written = parts.next()?;
    let mut segments = Vec::new();
    for segment in written.split('/') {
        match segment {
            "" | "." => {},
            ".." if segments.last().is_some_and(|previous| *previous != "..") => {
                segments.pop();
            },
            ".." => segments.push(".."),
            name => segments.push(name),
        }
    }
    let normalized = segments.join("/");
    Some(if written.starts_with('/') {
        format!("/{normalized}")
    } else {
        normalized
    })
}

#[cfg(test)]
#[path = "tests/duplicate_mod.rs"]
mod tests;
