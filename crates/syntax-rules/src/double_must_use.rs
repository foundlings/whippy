use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::{
    method_signature::{arguments, bare_name, base_path, header, output},
    method_types::WrittenTypes,
};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::double_must_use",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(
    function: &ast::Fn,
    owner: &SyntaxNode,
    self_name: Option<&str>,
    types: &WrittenTypes,
) -> Option<Candidate> {
    if !has_active_reasonless_must_use(function) {
        return None;
    }
    if function
        .syntax()
        .parent()
        .is_some_and(|parent| ast::ExternItemList::can_cast(parent.kind()))
        || !must_use(&output(function)?, owner, self_name, types)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: header(function)?,
        message: "this function has a `#[must_use]` attribute with no message, but returns a type already considered as `#[must_use]`",
    })
}

#[must_use]
pub fn has_active_reasonless_must_use(function: &ast::Fn) -> bool {
    function.attrs().any(|attribute| {
        if attribute.simple_name().as_deref() == Some("must_use")
            && attribute.as_simple_atom().is_some()
        {
            return true;
        }
        let Some(ast::Meta::CfgAttrMeta(cfg_attr)) = attribute.meta() else {
            return false;
        };
        let Some(ast::CfgPredicate::CfgComposite(predicate)) = cfg_attr.cfg_predicate() else {
            return false;
        };
        if predicate
            .keyword()
            .is_none_or(|keyword| keyword.text() != "all")
            || predicate.cfg_predicates().next().is_some()
        {
            return false;
        }
        cfg_attr.metas().any(|meta| {
            matches!(meta, ast::Meta::PathMeta(path) if path.path().is_some_and(|path| {
                path.segment().and_then(|segment| segment.name_ref())
                    .is_some_and(|name| name.text() == "must_use")
                    && path.qualifier().is_none()
            }))
        })
    })
}

fn must_use(
    ty: &ast::Type,
    owner: &SyntaxNode,
    self_name: Option<&str>,
    types: &WrittenTypes,
) -> bool {
    #[expect(clippy::wildcard_enum_match_arm, reason = "only directly recognized must-use type forms are checked")]
    match ty {
        ast::Type::PathType(_) => path_must_use(ty, owner, self_name, types),
        ast::Type::TupleType(tuple) => {
            !tuple.fields().any(|ty| uninhabited(&ty, owner, types))
                && tuple.fields().any(|ty| must_use(&ty, owner, self_name, types))
        },
        ast::Type::ArrayType(array) => {
            array.const_arg().and_then(|length| length.expr()).is_some_and(|expr| {
                matches!(expr, ast::Expr::Literal(literal) if matches!(literal.kind(),
                    ast::LiteralKind::IntNumber(number) if number.split_into_parts().1.chars().any(|digit| digit != '0' && digit != '_')))
            }) && array.ty().is_some_and(|ty| must_use(&ty, owner, self_name, types))
        },
        ast::Type::ParenType(paren) => paren.ty().is_some_and(|ty| must_use(&ty, owner, self_name, types)),
        _ => false,
    }
}

fn path_must_use(
    ty: &ast::Type,
    owner: &SyntaxNode,
    self_name: Option<&str>,
    types: &WrittenTypes,
) -> bool {
    let Some(path) = base_path(ty) else {
        return false;
    };
    if let Some(name) = bare_name(ty) {
        let name = if name == "Self" {
            self_name.unwrap_or(&name)
        } else {
            &name
        };
        if let Some(declaration) = types.declaration(owner, name) {
            return !declaration.uninhabited
                && declaration.has_attribute("must_use")
                && !declaration.generic;
        }
    }
    if types.standard_path(owner, &path, "Result", "result") {
        let mut arguments = arguments(&path);
        let (Some(ok), Some(error)) = (arguments.next(), arguments.next()) else {
            return false;
        };
        if uninhabited(&error, owner, types) {
            return must_use(&ok, owner, self_name, types);
        }
        return true;
    }
    if types.standard_path(owner, &path, "Box", "boxed") {
        return arguments(&path)
            .next()
            .is_some_and(|ty| must_use(&ty, owner, self_name, types));
    }
    if types.standard_path(owner, &path, "ControlFlow", "ops") {
        let mut arguments = arguments(&path);
        let (Some(break_type), Some(continue_type)) = (arguments.next(), arguments.next()) else {
            return false;
        };
        return uninhabited(&break_type, owner, types)
            && must_use(&continue_type, owner, self_name, types);
    }
    false
}

fn uninhabited(ty: &ast::Type, owner: &SyntaxNode, types: &WrittenTypes) -> bool {
    matches!(ty, ast::Type::NeverType(_))
        || bare_name(ty)
            .and_then(|name| types.declaration(owner, &name))
            .is_some_and(|declaration| declaration.uninhabited)
        || base_path(ty)
            .is_some_and(|path| types.standard_path(owner, &path, "Infallible", "convert"))
}

#[cfg(test)]
#[path = "tests/double_must_use.rs"]
mod tests;
