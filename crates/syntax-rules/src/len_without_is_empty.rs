use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName, HasTypeBounds},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::{
    item_span,
    method_signature::{
        Receiver, arguments, bare_name, base_path, builtin_integer, exportable, header,
        only_receiver, output,
    },
    method_types::WrittenTypes,
};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::len_without_is_empty",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Direct,
    Option,
    Result,
}

fn shape(
    ty: &ast::Type,
    node: &SyntaxNode,
    types: &WrittenTypes,
    payload: impl Fn(&str) -> bool,
) -> Option<Shape> {
    let matches_payload = |name: &str| payload(name) && !types.shadows(node, name);
    if bare_name(ty).as_deref().is_some_and(matches_payload) {
        return Some(Shape::Direct);
    }
    let path = base_path(ty)?;
    if !arguments(&path)
        .next()
        .as_ref()
        .and_then(bare_name)
        .as_deref()
        .is_some_and(matches_payload)
    {
        return None;
    }
    if types.standard_path(node, &path, "Option", "option") {
        Some(Shape::Option)
    } else if types.standard_path(node, &path, "Result", "result") {
        Some(Shape::Result)
    } else {
        None
    }
}

pub struct LengthMethod {
    pub candidate: Candidate,
    pub declaration: TextRange,
    pub name: String,
}

#[must_use]
pub fn check(
    function: &ast::Fn,
    implementation: &ast::Impl,
    name: &str,
    types: &WrittenTypes,
) -> Option<LengthMethod> {
    if function.name()?.text() != "len" || !exportable(function) {
        return None;
    }
    let node = implementation.syntax();
    let declaration = if let Some(target) = types.alias_target(node, name) {
        types.declaration(node, target)?
    } else {
        types.declaration(node, name)?
    };
    if !declaration.exported {
        return None;
    }
    let receiver = only_receiver(function)?;
    let length = shape(&output(function)?, node, types, builtin_integer)?;
    let implementation_names = types.alias_target(node, name).map_or_else(
        || vec![name.to_owned()],
        |target| vec![name.to_owned(), target.to_owned()],
    );
    let emptiness = implementation_names
        .iter()
        .flat_map(|implementation_name| types.implementations(node, implementation_name))
        .filter(|implementation| implementation.trait_().is_none())
        .filter_map(ast::Impl::assoc_item_list)
        .flat_map(|items| methods(&items))
        .find(|function| {
            function
                .name()
                .is_some_and(|name| name.text() == "is_empty")
        });
    let message = match emptiness {
        None => "type has a public `len` method, but no `is_empty` method",
        Some(function) if !exportable(&function) => {
            "type has a public `len` method, but a private `is_empty` method"
        },
        Some(function) => {
            let parameters = function.param_list()?;
            if parameters
                .self_param()
                .is_some_and(|receiver| receiver.ty().is_some())
            {
                return None;
            }
            let matching_receiver = only_receiver(&function).is_some_and(|actual| {
                receiver == actual || receiver == Receiver::Mutable && actual == Receiver::Shared
            });
            let matching_result = output(&function)
                .and_then(|ty| shape(&ty, node, types, |name| name == "bool"))
                .is_some_and(|result| result == Shape::Direct || result == length);
            if matching_receiver && matching_result {
                return None;
            }
            "type has a public `len` method, but the `is_empty` method has an unexpected signature"
        },
    };
    Some(LengthMethod {
        candidate: Candidate {
            lint: &LINT,
            range: header(function)?,
            message,
        },
        declaration: declaration.range,
        name: name.to_owned(),
    })
}

fn methods(items: &ast::AssocItemList) -> impl Iterator<Item = ast::Fn> + use<> {
    items.assoc_items().filter_map(|item| match item {
        ast::AssocItem::Fn(function) => Some(function),
        ast::AssocItem::Const(_) | ast::AssocItem::MacroCall(_) | ast::AssocItem::TypeAlias(_) => {
            None
        },
    })
}

#[must_use]
pub fn check_trait(trait_item: &ast::Trait, types: &WrittenTypes) -> Option<Candidate> {
    if !exportable(trait_item) {
        return None;
    }
    let list = trait_item.assoc_item_list()?;
    let mut length = false;
    for function in methods(&list) {
        let Some(name) = function.name() else {
            continue;
        };
        if function.param_list().is_some_and(|parameters| {
            parameters.self_param().is_some() && parameters.params().next().is_none()
        }) {
            match name.text() {
                "len" => length = true,
                "is_empty" => return None,
                _ => {},
            }
        }
    }
    if !length || inherited_is_empty(trait_item, types, &mut Vec::new()) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: item_span(trait_item.syntax())?,
        message: "trait has a `len` method but no `is_empty` method",
    })
}

fn inherited_is_empty(
    trait_item: &ast::Trait,
    types: &WrittenTypes,
    visited: &mut Vec<String>,
) -> bool {
    let Some(name) = trait_item.name().map(|name| name.text().to_string()) else {
        return false;
    };
    if visited.iter().any(|visited_name| visited_name == &name) {
        return false;
    }
    visited.push(name);
    let has_method = |item: &ast::Trait| {
        item.assoc_item_list().is_some_and(|list| {
            methods(&list).any(|function| {
                function.name().is_some_and(|found| found.text() == "is_empty")
                    && function.param_list().is_some_and(|parameters| {
                        parameters.self_param().is_some() && parameters.params().next().is_none()
                    })
            })
        })
    };
    let bounds = trait_item
        .type_bound_list()
        .into_iter()
        .flat_map(|list| list.bounds());
    for bound in bounds {
        let Some(ty) = bound.ty() else {
            continue;
        };
        let ast::Type::PathType(path_type) = ty else {
            continue;
        };
        let Some(path) = path_type.path() else {
            continue;
        };
        let Some(super_name) = path.segment().and_then(|segment| segment.name_ref()) else {
            continue;
        };
        if path.qualifier().is_some()
            || path
                .syntax()
                .descendants()
                .any(|node| ast::GenericArgList::can_cast(node.kind()))
        {
            continue;
        }
        if let Some(super_trait) = types.trait_item(trait_item.syntax(), super_name.text())
            && (has_method(&super_trait) || inherited_is_empty(&super_trait, types, visited))
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
#[path = "tests/len_without_is_empty.rs"]
mod tests;
