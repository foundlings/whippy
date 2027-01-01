//! Written same-file multiple inherent implementation blocks for local types.
use std::collections::HashMap;

use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasAttrs, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::multiple_inherent_impl",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct ImplKey {
    type_module: Vec<String>,
    target: String,
    generics: String,
    test_partition: bool,
}

fn item_module(node: &SyntaxNode) -> Vec<String> {
    let mut names = node
        .ancestors()
        .filter_map(ast::Module::cast)
        .filter_map(|module| module.name().map(|name| name.text().to_owned()))
        .collect::<Vec<_>>();
    names.reverse();
    names
}

fn in_test_partition(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ast::Module::cast(ancestor.clone()).is_some_and(|module| {
            module.attrs().any(|attr| {
                attr.simple_name().as_deref() == Some("cfg")
                    && attr.syntax().text().to_string().replace(' ', "") == "#[cfg(test)]"
            })
        })
    }) || node
        .children()
        .filter_map(ast::Attr::cast)
        .any(|attr| {
            attr.simple_name().as_deref() == Some("cfg")
                && attr.syntax().text().to_string().replace(' ', "") == "#[cfg(test)]"
        })
}

fn has_lint_attribute(node: &SyntaxNode, name: &str) -> bool {
    node.children().filter_map(ast::Attr::cast).any(|attr| {
        matches!(attr.simple_name().as_deref(), Some("allow" | "expect"))
            && {
                let text = attr.syntax().text().to_string().replace(' ', "");
                text.contains(name)
                    || text.contains("clippy::all")
                    || text.contains("clippy::restriction")
                    || text.contains("warnings")
            }
    })
}

fn local_type_names(root: &SyntaxNode) -> HashMap<(Vec<String>, String), bool> {
    root.descendants()
        .filter_map(|node| {
            let (name, syntax) = if let Some(item) = ast::Struct::cast(node.clone()) {
                (item.name()?, item.syntax().clone())
            } else if let Some(item) = ast::Enum::cast(node.clone()) {
                (item.name()?, item.syntax().clone())
            } else if let Some(item) = ast::Union::cast(node.clone()) {
                (item.name()?, item.syntax().clone())
            } else {
                return None;
            };
            Some(((item_module(&syntax), name.text().to_owned()),
                has_lint_attribute(&syntax, "multiple_inherent_impl")))
        })
        .collect()
}

fn target_key(
    implementation: &ast::Impl,
    module: &[String],
    local_types: &HashMap<(Vec<String>, String), bool>,
) -> Option<(Vec<String>, String, bool)> {
    if implementation.trait_().is_some() {
        return None;
    }
    let target = implementation.self_ty()?;
    let ast::Type::PathType(path_type) = target else {
        return None;
    };
    let path = path_type.path()?;
    let segments = path
        .segments()
        .map(|segment| segment.name_ref().map(|name| name.text().to_owned()))
        .collect::<Option<Vec<_>>>()?;
    let (name, owner) = segments.split_last()?;
    let mut owner_path = module.to_vec();
    if owner.first().is_some_and(|part| part == "crate") {
        owner_path.clear();
        owner_path.extend(owner.iter().skip(1).cloned());
    } else if owner.first().is_some_and(|part| part == "self") {
        owner_path.extend(owner.iter().skip(1).cloned());
    } else if owner.iter().any(|part| part == "super") {
        for part in owner {
            if part == "super" {
                owner_path.pop()?;
            } else {
                owner_path.push(part.clone());
            }
        }
    } else {
        owner_path.extend(owner.iter().cloned());
    }
    let type_allowed = local_types.get(&(owner_path.clone(), name.clone()))?;
    let generic_args = path
        .segments()
        .last()
        .and_then(|segment| segment.generic_arg_list())
        .map_or_else(String::new, |args| args.syntax().text().to_string().replace(' ', ""));
    Some((owner_path, format!("{name}{generic_args}"), *type_allowed))
}

fn implementation_key(
    implementation: &ast::Impl,
    local_types: &HashMap<(Vec<String>, String), bool>,
) -> Option<ImplKey> {
    let syntax = implementation.syntax();
    let module = item_module(syntax);
    let (type_module, target, type_allowed) = target_key(implementation, &module, local_types)?;
    if type_allowed {
        return None;
    }
    let generics = implementation
        .generic_param_list()
        .into_iter()
        .flat_map(|params| params.generic_params())
        .filter_map(|parameter| {
            let bounded = match &parameter {
                ast::GenericParam::TypeParam(parameter) => parameter
                    .type_bound_list()
                    .is_some_and(|bounds| bounds.bounds().next().is_some()),
                ast::GenericParam::LifetimeParam(parameter) => parameter
                    .type_bound_list()
                    .is_some_and(|bounds| bounds.bounds().next().is_some()),
                ast::GenericParam::ConstParam(_) => false,
            };
            bounded.then(|| parameter.syntax().text().to_string().replace(' ', ""))
        })
        .collect::<String>();
    let where_clause = implementation
        .where_clause()
        .map_or_else(String::new, |clause| clause.syntax().text().to_string().replace(' ', ""));
    Some(ImplKey {
        type_module,
        target,
        generics: format!("{generics}{where_clause}"),
        test_partition: in_test_partition(syntax),
    })
}

/// Collect duplicate local inherent blocks in a single written source file.
#[must_use]
pub fn check(root: &SyntaxNode) -> Vec<Candidate> {
    let local_types = local_type_names(root);
    let mut first = HashMap::<ImplKey, TextRange>::new();
    let mut candidates = Vec::new();
    for implementation in root.descendants().filter_map(ast::Impl::cast) {
        let syntax = implementation.syntax();
        if has_lint_attribute(syntax, "multiple_inherent_impl") {
            continue;
        }
        let Some(key) = implementation_key(&implementation, &local_types) else {
            continue;
        };
        let start = crate::item_span(syntax).map_or_else(|| syntax.text_range().start(), |span| span.start());
        if first.contains_key(&key) {
            candidates.push(Candidate {
                lint: &LINT,
                range: TextRange::new(start, syntax.text_range().end()),
                message: "multiple implementations of this structure",
            });
        } else {
            first.insert(key, TextRange::new(start, syntax.text_range().end()));
        }
    }
    candidates
}

#[cfg(test)]
#[path = "tests/multiple_inherent_impl.rs"]
mod tests;
