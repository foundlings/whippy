use std::collections::BTreeSet;

use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode,
    ast::{self, HasAttrs, HasGenericParams, HasName, HasTypeBounds},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_maybe_sized",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

enum Binding {
    LocalTrait(ast::Trait),
    Uncertain,
    Prelude,
}

fn import_might_bind(import: &ast::Use, name: &str) -> bool {
    import
        .syntax()
        .descendants()
        .filter_map(ast::UseTree::cast)
        .any(|tree| {
            if tree.star_token().is_some() {
                return true;
            }
            if tree.use_tree_list().is_some() {
                return false;
            }
            if let Some(rename) = tree.rename() {
                return rename
                    .name()
                    .and_then(|name| name.ident_token())
                    .is_some_and(|token| crate::identifier(&token) == name);
            }
            tree.path()
                .and_then(|path| path.segment())
                .and_then(|segment| segment.name_ref())
                .and_then(|reference| reference.syntax().first_token())
                .is_some_and(|token| {
                    matches!(token.text(), "self") || crate::identifier(&token) == name
                })
        })
}

fn named_binding(scope: &SyntaxNode, name: &str) -> Option<Binding> {
    let mut local_trait = None;
    for child in scope.children() {
        if let Some(import) = ast::Use::cast(child.clone()) {
            if import_might_bind(&import, name) {
                return Some(Binding::Uncertain);
            }
        } else if let Some(external) = ast::ExternCrate::cast(child.clone()) {
            let binding = match external.rename() {
                Some(rename) => rename.name().and_then(|name| name.ident_token()),
                None => external.name_ref().and_then(|name| name.ident_token()),
            };
            if binding.is_some_and(|token| crate::identifier(&token) == name) {
                return Some(Binding::Uncertain);
            }
        } else if ast::AnyHasName::cast(child.clone())
            .and_then(|item| item.name()?.ident_token())
            .is_some_and(|token| crate::identifier(&token) == name)
        {
            let Some(declaration) = ast::Trait::cast(child) else {
                return Some(Binding::Uncertain);
            };
            if declaration.attrs().next().is_some() || local_trait.is_some() {
                return Some(Binding::Uncertain);
            }
            local_trait = Some(declaration);
        }
    }
    local_trait.map(Binding::LocalTrait)
}

fn lexical_binding(node: &SyntaxNode, name: &str) -> Binding {
    for scope in node.ancestors() {
        if let Some(item) = ast::AnyHasGenericParams::cast(scope.clone())
            && let Some(parameters) = item.generic_param_list()
            && parameters.generic_params().any(|parameter| {
                let ast::GenericParam::TypeParam(parameter) = parameter else {
                    return false;
                };
                parameter
                    .name()
                    .and_then(|name| name.ident_token())
                    .is_some_and(|token| crate::identifier(&token) == name)
            })
        {
            return Binding::Uncertain;
        }
        if matches!(
            scope.kind(),
            SyntaxKind::STMT_LIST | SyntaxKind::ITEM_LIST | SyntaxKind::SOURCE_FILE
        ) && let Some(local) = named_binding(&scope, name)
        {
            return local;
        }
        if ast::ItemList::can_cast(scope.kind()) {
            break;
        }
    }
    if node
        .ancestors()
        .filter_map(ast::AnyHasAttrs::cast)
        .any(|scope| {
            scope
                .attrs()
                .any(|attr| attr.simple_name().as_deref() == Some("no_implicit_prelude"))
        })
    {
        Binding::Uncertain
    } else {
        Binding::Prelude
    }
}

fn bound_name(ty: &ast::Type) -> Option<ra_ap_syntax::SyntaxToken> {
    let ast::Type::PathType(path) = ty else {
        return None;
    };
    let path = path.path()?;
    if path.qualifier().is_some() || path.coloncolon_token().is_some() {
        return None;
    }
    path.segment()?.name_ref()?.ident_token()
}

fn standard_sized(ty: &ast::Type) -> bool {
    if let Some(name) = crate::plain_type_name(ty) {
        return crate::identifier(&name) == "Sized"
            && matches!(lexical_binding(ty.syntax(), "Sized"), Binding::Prelude);
    }
    standard_trait(ty, "marker", "Sized")
}

fn standard_trait(ty: &ast::Type, module: &str, name: &str) -> bool {
    let ast::Type::PathType(path) = ty else {
        return false;
    };
    let Some(path) = path.path() else {
        return false;
    };
    if path
        .segment()
        .and_then(|segment| segment.name_ref())
        .and_then(|name| name.ident_token())
        .is_none_or(|token| crate::identifier(&token) != name)
    {
        return false;
    }
    let Some(prefix) = path.qualifier() else {
        return false;
    };
    ["std", "core"].into_iter().any(|root| {
        (crate::spelling(prefix.syntax(), &[root, "::", module])
            || crate::spelling(prefix.syntax(), &["::", root, "::", module]))
            && matches!(lexical_binding(ty.syntax(), root), Binding::Prelude)
    })
}

fn requires_sized(bounds: &[ast::TypeBound]) -> bool {
    let mut pending = bounds.to_vec();
    let mut visited = BTreeSet::new();
    while let Some(bound) = pending.pop() {
        if bound.question_mark_token().is_some() || bound.tilde_token().is_some() {
            continue;
        }
        let Some(ty) = bound.ty() else {
            continue;
        };
        if standard_sized(&ty)
            || [
                ("clone", "Clone"),
                ("marker", "Copy"),
                ("default", "Default"),
                ("convert", "From"),
                ("convert", "Into"),
                ("convert", "TryFrom"),
                ("convert", "TryInto"),
            ]
            .into_iter()
            .any(|(module, name)| standard_trait(&ty, module, name))
        {
            return true;
        }
        let Some(name) = bound_name(&ty) else {
            continue;
        };
        let name = crate::identifier(&name);
        match lexical_binding(ty.syntax(), name) {
            Binding::Prelude
                if matches!(
                    name,
                    "Clone" | "Copy" | "Default" | "From" | "Into" | "TryFrom" | "TryInto"
                ) =>
            {
                return true;
            },
            Binding::LocalTrait(declaration) => {
                if visited.insert(declaration.syntax().text_range().start())
                    && let Some(bounds) = declaration.type_bound_list()
                {
                    pending.extend(bounds.bounds());
                }
            },
            Binding::Prelude | Binding::Uncertain => {},
        }
    }
    false
}

fn report(bounds: &[ast::TypeBound], candidates: &mut Vec<Candidate>) {
    if let Some(relaxation) = bounds.iter().find(|bound| {
        bound.question_mark_token().is_some() && bound.ty().is_some_and(|ty| standard_sized(&ty))
    }) && requires_sized(bounds)
    {
        candidates.push(Candidate {
            lint: &LINT,
            range: relaxation.syntax().text_range(),
            message: "`?Sized` bound is ignored because of a `Sized` requirement",
        });
    }
}

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    if let Some(opaque) = crate::syntax_cast::<ast::ImplTraitType>(node) {
        if opaque
            .syntax()
            .ancestors()
            .skip(1)
            .find(|ancestor| {
                matches!(
                    ancestor.kind(),
                    SyntaxKind::PARAM | SyntaxKind::RET_TYPE | SyntaxKind::IMPL_TRAIT_TYPE
                )
            })
            .is_some_and(|ancestor| ast::Param::can_cast(ancestor.kind()))
            && let Some(bounds) = opaque.type_bound_list()
        {
            report(&bounds.bounds().collect::<Vec<_>>(), candidates);
        }
        return;
    }
    let Some(owner) = crate::syntax_cast::<ast::AnyHasGenericParams>(node) else {
        return;
    };
    let Some(parameters) = owner.generic_param_list() else {
        return;
    };
    let clause = owner.where_clause();
    if !parameters
        .syntax()
        .descendants_with_tokens()
        .any(|element| element.kind() == SyntaxKind::QUESTION)
        && !clause.as_ref().is_some_and(|clause| {
            clause
                .syntax()
                .descendants_with_tokens()
                .any(|element| element.kind() == SyntaxKind::QUESTION)
        })
    {
        return;
    }
    for parameter in parameters.generic_params() {
        let ast::GenericParam::TypeParam(parameter) = parameter else {
            continue;
        };
        let Some(name) = parameter.name().and_then(|name| name.ident_token()) else {
            continue;
        };
        let mut bounds: Vec<_> = parameter
            .type_bound_list()
            .into_iter()
            .flat_map(|list| list.bounds())
            .collect();
        if let Some(clause) = &clause {
            bounds.extend(
                clause
                    .predicates()
                    .filter(|predicate| predicate.for_binder().is_none())
                    .filter(|predicate| {
                        predicate
                            .ty()
                            .and_then(|ty| crate::plain_type_name(&ty))
                            .is_some_and(|subject| {
                                crate::identifier(&subject) == crate::identifier(&name)
                            })
                    })
                    .filter_map(|predicate| predicate.type_bound_list())
                    .flat_map(|list| list.bounds()),
            );
        }
        report(&bounds, candidates);
    }
}

#[cfg(test)]
#[path = "tests/needless_maybe_sized.rs"]
mod tests;
