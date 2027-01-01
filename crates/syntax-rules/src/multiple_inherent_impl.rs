//! Written same-file multiple inherent implementation blocks for local types.
use std::collections::{HashMap, HashSet};

use ra_ap_syntax::ast::HasTypeBounds;
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName, ast::HasGenericParams, ast::HasGenericArgs};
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
    partition: Partition,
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

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Partition {
    Ordinary,
    Test,
}

fn partition(node: &SyntaxNode) -> Option<Partition> {
    let mut result = Partition::Ordinary;
    for owner in node.ancestors() {
        if ast::Fn::can_cast(owner.kind()) {
            return None;
        }
        if owner != *node && !ast::Module::can_cast(owner.kind()) {
            continue;
        }
        for attr in owner.children().filter_map(ast::Attr::cast) {
            match attr.simple_name().as_deref() {
                Some("cfg") => {
                    let (_, tree) = attr.as_simple_call()?;
                    if !crate::spelling(tree.syntax(), &["(", "test", ")"]) {
                        return None;
                    }
                    result = Partition::Test;
                },
                Some("cfg_attr") => return None,
                _ => {},
            }
        }
    }
    Some(result)
}

fn suppressed(node: &SyntaxNode) -> bool {
    node.children().filter_map(ast::Attr::cast).any(|attr| {
        let Some((level, tree)) = attr.as_simple_call() else {
            return false;
        };
        matches!(level.as_str(), "allow" | "expect")
            && crate::attribute_arguments::split(&tree).any(|arg| {
                let tokens = arg
                    .iter()
                    .filter_map(|part| part.as_token())
                    .filter(|token| !token.kind().is_trivia())
                    .map(|token| token.text())
                    .collect::<Vec<_>>();
                matches!(
                    tokens.as_slice(),
                    ["warnings"]
                        | ["clippy", "::", "restriction" | "multiple_inherent_impl"]
                        | ["clippy", ":", ":", "restriction" | "multiple_inherent_impl"]
                )
            })
    })
}

/// Accumulate only declarations and inherent blocks during the shared syntax walk.
#[derive(Default)]
pub struct Blocks {
    types: Vec<ast::Adt>,
    blocks: Vec<ast::Impl>,
}

impl Blocks {
    pub fn observe(&mut self, node: &SyntaxNode) {
        if ast::Adt::can_cast(node.kind()) {
            self.types.extend(ast::Adt::cast(node.clone()));
        } else if ast::Impl::can_cast(node.kind()) {
            self.blocks
                .extend(ast::Impl::cast(node.clone()).filter(|block| block.trait_().is_none()));
        }
    }

    #[must_use]
    pub fn finish(self) -> Vec<Candidate> {
        if self.blocks.len() < 2 || self.types.is_empty() {
            return Vec::new();
        }
        let local_types = self
            .types
            .into_iter()
            .filter_map(|item| {
                let syntax = item.syntax();
                partition(syntax)?;
                Some((
                    (item_module(syntax), item.name()?.text().to_owned()),
                    suppressed(syntax),
                ))
            })
            .collect();
        let mut seen = HashSet::new();
        self.blocks
            .into_iter()
            .filter_map(|implementation| {
                let syntax = implementation.syntax();
                if suppressed(syntax)
                    || seen.insert(implementation_key(&implementation, &local_types)?)
                {
                    return None;
                }
                Some(Candidate {
                    lint: &LINT,
                    range: crate::item_span(syntax)?,
                    message: "multiple implementations of this structure",
                })
            })
            .collect()
    }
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
        .map_or_else(String::new, |args| {
            args.syntax().text().to_string().replace(' ', "")
        });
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
        .map_or_else(String::new, |clause| {
            clause.syntax().text().to_string().replace(' ', "")
        });
    Some(ImplKey {
        type_module,
        target,
        generics: format!("{generics}{where_clause}"),
        partition: partition(syntax)?,
    })
}

#[cfg(test)]
#[path = "tests/multiple_inherent_impl.rs"]
mod tests;
