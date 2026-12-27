use std::collections::BTreeMap;

use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode, SyntaxToken,
    ast::{self, HasGenericParams, HasTypeBounds},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

static LINT: Lint<'static> = Lint {
    name: "clippy::needless_lifetimes",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[derive(Default)]
struct Inputs {
    direct: Vec<Option<SyntaxToken>>,
    opaque: bool,
}

fn has_higher_ranked_impl_trait(ty: &ast::Type) -> bool {
    let tokens = ty
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text().to_owned())
        .collect::<Vec<_>>();
    tokens.iter().any(|token| token == "impl")
        && tokens
            .windows(2)
            .any(|pair| pair[0] == "for" && pair[1] == "<")
}

fn contains_macro_type(ty: &ast::Type) -> bool {
    ty.syntax()
        .descendants()
        .any(|node| ast::MacroType::can_cast(node.kind()))
}

fn has_lifetime_bearing_fn_pointer(ty: &ast::Type) -> bool {
    ty.syntax().descendants().any(|node| {
        ast::FnPtrType::can_cast(node.kind())
            && node
                .descendants_with_tokens()
                .filter_map(NodeOrToken::into_token)
                .any(|token| token.kind() == SyntaxKind::LIFETIME_IDENT)
    })
}

fn output_is_opaque(ty: &ast::Type) -> bool {
    ty.syntax().descendants().any(|node| {
        ast::ImplTraitType::can_cast(node.kind())
            || ast::DynTraitType::can_cast(node.kind())
            || ast::MacroType::can_cast(node.kind())
            || ast::InferType::can_cast(node.kind())
            || ast::PatternType::can_cast(node.kind())
            || ast::FnPtrType::can_cast(node.kind())
                && node
                    .descendants_with_tokens()
                    .filter_map(NodeOrToken::into_token)
                    .any(|token| token.kind() == SyntaxKind::LIFETIME_IDENT)
    })
}

fn output_references(ty: &ast::Type) -> Vec<SyntaxToken> {
    ty.syntax()
        .descendants()
        .filter_map(ast::RefType::cast)
        .filter_map(|reference| reference.lifetime())
        .filter_map(|lifetime| lifetime.lifetime_ident_token())
        .collect()
}

fn inputs(function: &ast::Fn) -> Option<Inputs> {
    let mut result = Inputs::default();
    let list = function.param_list()?;
    if let Some(receiver) = list.self_param() {
        // Typed receivers can have different elision rules and MSRV constraints.
        if receiver.colon_token().is_some() {
            return None;
        }
        if receiver.amp_token().is_some() {
            result.direct.push(
                receiver
                    .lifetime()
                    .as_ref()
                    .and_then(ast::Lifetime::lifetime_ident_token),
            );
        }
    }
    for param in list.params() {
        let ty = param.ty()?;
        let has_non_drop_trait_object = ty.syntax().descendants().any(|node| {
            ast::DynTraitType::can_cast(node.kind()) && !node.to_string().contains("dyn Drop")
        });
        result.opaque |= has_higher_ranked_impl_trait(&ty)
            || contains_macro_type(&ty)
            || has_non_drop_trait_object
            || has_lifetime_bearing_fn_pointer(&ty);
        if let ast::Type::RefType(reference) = ty {
            result.direct.push(
                reference
                    .lifetime()
                    .as_ref()
                    .and_then(ast::Lifetime::lifetime_ident_token),
            );
        }
    }
    Some(result)
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let function = ast::Fn::cast(node.clone())?;
    let generics = function.generic_param_list()?;
    if function.abi().is_some()
        || node
            .parent()
            .is_some_and(|parent| ast::ExternItemList::can_cast(parent.kind()))
    {
        return None;
    }

    let mut lifetimes = Vec::new();
    for param in generics.generic_params() {
        match param {
            ast::GenericParam::LifetimeParam(param) if param.type_bound_list().is_none() => {
                lifetimes.push(param.lifetime()?.lifetime_ident_token()?);
            },
            ast::GenericParam::TypeParam(_) => {},
            ast::GenericParam::LifetimeParam(_) | ast::GenericParam::ConstParam(_) => return None,
        }
    }
    if lifetimes.is_empty() {
        return None;
    }
    let inputs = inputs(&function)?;
    let (output, output_opaque) = if let Some(output) = function.ret_type() {
        let ty = output.ty()?;
        (output_references(&ty), output_is_opaque(&ty))
    } else {
        (Vec::new(), false)
    };
    let mut occurrences = BTreeMap::<String, usize>::new();
    for token in node
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
    {
        if token.kind() == SyntaxKind::LIFETIME_IDENT {
            let count = occurrences.entry(token.text().to_owned()).or_default();
            *count = count.saturating_add(1);
        }
    }

    // Any other occurrence binds the name outside this direct input and output,
    // including another input, a nested reference or a use in the body.
    let first = lifetimes.into_iter().find(|lifetime| {
        let name = lifetime.text();
        let input_count = inputs
            .direct
            .iter()
            .flatten()
            .filter(|input| input.text() == name)
            .count();
        if input_count != 1 || output_opaque {
            return false;
        }
        let output_count = output
            .iter()
            .filter(|reference| reference.text() == name)
            .count();
        if output_count > 0 && (inputs.direct.len() != 1 || inputs.opaque) {
            return false;
        }
        occurrences.get(name) == Some(&(1 + input_count + output_count))
    })?;
    Some(Candidate {
        lint: &LINT,
        range: first.text_range(),
        message: "explicit lifetimes could be elided",
    })
}

#[cfg(test)]
#[path = "tests/needless_lifetimes.rs"]
mod tests;
