use std::collections::{BTreeMap, BTreeSet};

use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode, SyntaxToken,
    ast::{self, HasGenericParams, HasName, HasTypeBounds},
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
    /// An opaque type might contribute another lifetime even without a written reference.
    opaque: bool,
}

fn lifetime_free(ty: ast::Type, parameters: &BTreeSet<String>) -> bool {
    match ty {
        ast::Type::PathType(path) => path.path().is_some_and(|path| {
            let text = path.syntax().text().to_string();
            parameters.contains(&text)
                || matches!(
                    text.as_str(),
                    "bool"
                        | "char"
                        | "str"
                        | "i8"
                        | "i16"
                        | "i32"
                        | "i64"
                        | "i128"
                        | "isize"
                        | "u8"
                        | "u16"
                        | "u32"
                        | "u64"
                        | "u128"
                        | "usize"
                        | "f16"
                        | "f32"
                        | "f64"
                        | "f128"
                )
        }),
        ast::Type::NeverType(_) => true,
        ast::Type::ArrayType(array) => array.ty().is_some_and(|ty| lifetime_free(ty, parameters)),
        ast::Type::SliceType(slice) => slice.ty().is_some_and(|ty| lifetime_free(ty, parameters)),
        ast::Type::TupleType(tuple) => tuple.fields().all(|ty| lifetime_free(ty, parameters)),
        ast::Type::ParenType(paren) => paren.ty().is_some_and(|ty| lifetime_free(ty, parameters)),
        ast::Type::PtrType(ptr) => ptr.ty().is_some_and(|ty| lifetime_free(ty, parameters)),
        ast::Type::DynTraitType(_)
        | ast::Type::FnPtrType(_)
        | ast::Type::ForType(_)
        | ast::Type::ImplTraitType(_)
        | ast::Type::InferType(_)
        | ast::Type::MacroType(_)
        | ast::Type::PatternType(_)
        | ast::Type::RefType(_) => false,
    }
}

fn inputs(function: &ast::Fn, parameters: &BTreeSet<String>) -> Option<Inputs> {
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
        if let ast::Type::RefType(reference) = ty {
            result.direct.push(
                reference
                    .lifetime()
                    .as_ref()
                    .and_then(ast::Lifetime::lifetime_ident_token),
            );
            result.opaque |= !lifetime_free(reference.ty()?, parameters);
        } else {
            result.opaque |= !lifetime_free(ty, parameters);
        }
    }
    Some(result)
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let function = ast::Fn::cast(node.clone())?;
    let generics = function.generic_param_list()?;
    if function.where_clause().is_some()
        || function.abi().is_some()
        || node
            .parent()
            .is_some_and(|parent| ast::ExternItemList::can_cast(parent.kind()))
    {
        return None;
    }

    let mut lifetimes = Vec::new();
    let mut parameters = BTreeSet::new();
    for param in generics.generic_params() {
        match param {
            ast::GenericParam::LifetimeParam(param) if param.type_bound_list().is_none() => {
                lifetimes.push(param.lifetime()?.lifetime_ident_token()?);
            },
            ast::GenericParam::TypeParam(param) if param.type_bound_list().is_none() => {
                parameters.insert(param.name()?.text().to_string());
            },
            ast::GenericParam::LifetimeParam(_)
            | ast::GenericParam::TypeParam(_)
            | ast::GenericParam::ConstParam(_) => return None,
        }
    }
    if lifetimes.is_empty() {
        return None;
    }
    let inputs = inputs(&function, &parameters)?;
    let output = if let Some(output) = function.ret_type() {
        let ty = output.ty()?;
        if let ast::Type::RefType(reference) = ty {
            reference
                .lifetime()
                .as_ref()
                .and_then(ast::Lifetime::lifetime_ident_token)
        } else {
            lifetime_free(ty, &parameters).then_some(None)?
        }
    } else {
        None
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
        if !inputs
            .direct
            .iter()
            .flatten()
            .any(|input| input.text() == name)
        {
            return false;
        }
        let in_output = output.as_ref().is_some_and(|output| output.text() == name);
        if in_output && (inputs.opaque || inputs.direct.len() != 1) {
            return false;
        }
        let expected = if in_output { 3 } else { 2 };
        occurrences.get(name) == Some(&expected)
    })?;
    Some(Candidate {
        lint: &LINT,
        range: first.text_range(),
        message: "explicit lifetimes could be elided",
    })
}
