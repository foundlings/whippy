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
    let target = types.alias_target(node, name);
    let declaration = types.unique_declaration(node, target.unwrap_or(name))?;
    if !declaration.exported {
        return None;
    }
    let receiver = only_receiver(function)?;
    let length = shape(&output(function)?, node, types, builtin_integer)?;
    let emptiness = std::iter::once(name)
        .chain(target)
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
    if !length || !proves_no_inherited_empty(trait_item, types) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: item_span(trait_item.syntax())?,
        message: "trait has a `len` method but no `is_empty` method",
    })
}

/// Unknown bounds can supply is_empty. Keep those cases quiet.
fn proves_no_inherited_empty<'a>(root: &'a ast::Trait, types: &'a WrittenTypes) -> bool {
    let mut pending = vec![root];
    let mut visited = std::collections::HashSet::new();
    while let Some(item) = pending.pop() {
        if !visited.insert(item.syntax().text_range()) {
            continue;
        }
        for bound in item
            .type_bound_list()
            .into_iter()
            .flat_map(|list| list.bounds())
        {
            let Some(ast::Type::PathType(path_type)) = bound.ty() else {
                return false;
            };
            let Some(path) = path_type.path() else {
                return false;
            };
            let Some(name) = path.as_single_name_ref() else {
                return false;
            };
            if path
                .syntax()
                .descendants()
                .any(|node| ast::GenericArgList::can_cast(node.kind()))
            {
                return false;
            }
            let Some(parent) = types.trait_item(item.syntax(), name.text()) else {
                if name.text() == "Sized" && !types.shadows(item.syntax(), "Sized") {
                    continue;
                }
                return false;
            };
            let Some(list) = parent.assoc_item_list() else {
                return false;
            };
            if methods(&list).any(|function| {
                function.name().is_some_and(|n| n.text() == "is_empty")
                    && only_receiver(&function).is_some()
            }) {
                return false;
            }
            pending.push(parent);
        }
    }
    true
}

#[cfg(test)]
#[path = "tests/len_without_is_empty.rs"]
mod tests;
