use std::collections::BTreeSet;
use ra_ap_syntax::{
    TextRange,
    ast::{HasGenericParams, HasVisibility},
};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::FutureCheck;
use whippy_levels::{Level, Lint};

use crate::future_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_async_fn",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(function: &ast::Fn) -> Option<Site> {
    if function.async_token().is_some() {
        return None;
    }
    let body = function.body()?;
    if body.statements().next().is_some() {
        return None;
    }
    let ast::Expr::BlockExpr(future) = body.tail_expr()? else {
        return None;
    };
    future.async_token()?;
    let return_type = function.ret_type()?.ty()?;
    if !captures_signature_lifetimes(function, &return_type) {
        return None;
    }
    let start = function
        .visibility()
        .map(|v| v.syntax().text_range().start())
        .or_else(|| function.fn_token().map(|token| token.text_range().start()))?;

    Some(Site {
        queried: return_type.syntax().text_range(),
        range: TextRange::new(start, function.syntax().text_range().end()),
        lint: &LINT,
        proof: FutureCheck::FunctionReturn,
        message: "this function can be simplified using the `async fn` syntax",
    })
}

fn captures_signature_lifetimes(function: &ast::Fn, return_type: &ast::Type) -> bool {
    let mut required = BTreeSet::new();
    if let Some(parameters) = function.generic_param_list() {
        for parameter in parameters.generic_params() {
            if let ast::GenericParam::LifetimeParam(parameter) = parameter
                && let Some(token) = parameter
                    .lifetime()
                    .and_then(|lifetime| lifetime.lifetime_ident_token())
            {
                required.insert(token.text().to_string());
            }
        }
    }

    let mut needs_inferred = false;
    if let Some(parameters) = function.param_list() {
        for parameter in parameters.params() {
            if let Some(ty) = parameter.ty() {
                for reference in ty.syntax().descendants().filter_map(ast::RefType::cast) {
                    let Some(lifetime) = reference.lifetime() else {
                        needs_inferred = true;
                        continue;
                    };
                    let Some(token) = lifetime.lifetime_ident_token() else {
                        return false;
                    };
                    if token.text() == "'static" {
                        continue;
                    }
                    if token.text() == "'_" {
                        needs_inferred = true;
                    } else {
                        required.insert(token.text().to_string());
                    }
                }
            }
        }
    }
    let ast::Type::ImplTraitType(opaque) = return_type else {
        return false;
    };
    if let Some(precise) = opaque.type_bound_list().and_then(|bounds| {
        bounds
            .bounds()
            .find_map(|bound| bound.use_bound_generic_args())
    }) {
        let mut captured = BTreeSet::new();
        for argument in precise.use_bound_generic_args() {
            if let ast::UseBoundGenericArg::Lifetime(lifetime) = argument {
                let Some(token) = lifetime.lifetime_ident_token() else {
                    return false;
                };
                captured.insert(token.text().to_owned());
            }
        }
        if let Some(receiver) = function.param_list().and_then(|params| params.self_param()) {
            let lifetime = if receiver.amp_token().is_some() {
                Some(receiver.lifetime())
            } else if let Some(ast::Type::RefType(reference)) = receiver.ty() {
                Some(reference.lifetime())
            } else {
                None
            };
            if let Some(lifetime) = lifetime {
                if let Some(token) = lifetime.and_then(|lt| lt.lifetime_ident_token()) {
                    match token.text() {
                        "'static" => {},
                        "'_" => needs_inferred = true,
                        name => {
                            required.insert(name.to_owned());
                        },
                    }
                } else {
                    needs_inferred = true;
                }
            }
        }
        return required.is_subset(&captured) && (!needs_inferred || captured.contains("'_"));
    }
    if required.is_empty() && !needs_inferred {
        return true;
    }
    let mut captured = BTreeSet::new();
    if let Some(bounds) = opaque.type_bound_list() {
        for bound in bounds.bounds() {
            if let Some(token) = bound
                .lifetime()
                .and_then(|lifetime| lifetime.lifetime_ident_token())
            {
                captured.insert(token.text().to_string());
            }
        }
    }
    required.is_subset(&captured) && (!needs_inferred || captured.contains("'_"))
}

#[cfg(test)]
#[path = "tests/manual_async_fn.rs"]
mod tests;
