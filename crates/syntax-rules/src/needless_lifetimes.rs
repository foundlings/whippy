use crate::{
    msrv::{self, Msrv},
    spelling,
};
use std::collections::{BTreeMap, BTreeSet};

use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode, SyntaxToken,
    ast::{self, HasGenericParams, HasName, HasTypeBounds},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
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
        // Anonymous references in a callable signature have their own binder.
        ast::Type::FnPtrType(_) => !has_explicit_lifetime(ty.syntax()),
        ast::Type::ImplTraitType(opaque) => independent_callable(&opaque),
        ast::Type::DynTraitType(_)
        | ast::Type::ForType(_)
        | ast::Type::InferType(_)
        | ast::Type::MacroType(_)
        | ast::Type::PatternType(_)
        | ast::Type::RefType(_) => false,
    }
}

// Explicit receiver lifetime elision requires Rust 1.81. This syntax pass
// cannot establish an inherited workspace or package version.
fn receiver_msrv(function: &ast::Fn) -> Option<()> {
    match msrv::local(function)? {
        Msrv::Explicit(major, minor) if (major, minor) >= (1, 81) => Some(()),
        Msrv::Explicit(..) | Msrv::Unspecified => None,
    }
}

fn typed_receiver(function: &ast::Fn, ty: ast::Type, result: &mut Inputs) -> Option<()> {
    if spelling(ty.syntax(), &["Box", "<", "Self", ">"]) {
        return Some(());
    }
    let ast::Type::RefType(reference) = ty else {
        return None;
    };
    let target = reference.ty()?;
    if !["Arc", "Rc"]
        .into_iter()
        .any(|name| spelling(target.syntax(), &[name, "<", "Self", ">"]))
    {
        return None;
    }
    receiver_msrv(function)?;
    result.direct.push(
        reference
            .lifetime()
            .as_ref()
            .and_then(ast::Lifetime::lifetime_ident_token),
    );
    Some(())
}

fn inputs(function: &ast::Fn, parameters: &BTreeSet<String>) -> Option<Inputs> {
    let mut result = Inputs::default();
    let list = function.param_list()?;
    if let Some(receiver) = list.self_param() {
        if receiver.colon_token().is_some() {
            typed_receiver(function, receiver.ty()?, &mut result)?;
        } else if receiver.amp_token().is_some() {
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

fn has_explicit_lifetime(node: &SyntaxNode) -> bool {
    node.descendants_with_tokens()
        .any(|element| element.kind() == SyntaxKind::LIFETIME_IDENT)
}

fn independent_callable(opaque: &ast::ImplTraitType) -> bool {
    !has_explicit_lifetime(opaque.syntax())
        && opaque.type_bound_list().is_some_and(|list| {
            let mut bounds = list.bounds();
            let Some(bound) = bounds.next() else {
                return false;
            };
            let Some(ast::Type::PathType(path)) = bound.ty() else {
                return false;
            };
            bounds.next().is_none()
                && bound.for_binder().is_none()
                && path
                    .path()
                    .and_then(|path| path.segment())
                    .is_some_and(|segment| segment.parenthesized_arg_list().is_some())
        })
}

fn output_is_opaque(ty: &ast::Type) -> bool {
    ty.syntax().descendants().any(|node| {
        ast::DynTraitType::can_cast(node.kind())
            || ast::MacroType::can_cast(node.kind())
            || ast::InferType::can_cast(node.kind())
            || ast::PatternType::can_cast(node.kind())
            || ast::FnPtrType::can_cast(node.kind()) && has_explicit_lifetime(&node)
            || ast::ImplTraitType::cast(node).is_some_and(|opaque| !independent_callable(&opaque))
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

pub enum Elision {
    Direct(Candidate),
    Object(Object),
    Impl(ImplElision),
}

pub struct ImplElision {
    pub candidate: Candidate,
    pub reference: ra_ap_syntax::TextRange,
    pub generic_edit: ra_ap_syntax::TextRange,
    pub reference_edit: ra_ap_syntax::TextRange,
    pub message: String,
}

pub struct Object {
    pub range: ra_ap_syntax::TextRange,
    path: ra_ap_syntax::TextRange,
}

impl Object {
    #[must_use]
    pub fn question(&self) -> whippy_evidence::Ask {
        whippy_evidence::Ask {
            span: whippy_evidence::Span {
                start: self.path.start().into(),
                end: self.path.end().into(),
            },
            want: whippy_evidence::Want::LifetimeFreeTrait,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &whippy_evidence::Facts) -> Option<Candidate> {
        let ask = self.question();
        facts
            .holds(ask.span, ask.want)
            .then(|| candidate(self.range))
    }
}

fn object_path(function: &ast::Fn) -> Option<ast::Path> {
    let params = function.param_list()?;
    let mut inputs = params.params();
    let ast::Type::RefType(reference) = inputs.next()?.ty()? else {
        return None;
    };
    if params.self_param().is_some() || inputs.next().is_some() {
        return None;
    }
    let ast::Type::DynTraitType(object) = reference.ty()? else {
        return None;
    };
    let mut bounds = object.type_bound_list()?.bounds();
    let bound = bounds.next()?;
    let ast::Type::PathType(ty) = bound.ty()? else {
        return None;
    };
    if bounds.next().is_some()
        || bound.for_binder().is_some()
        || ty.syntax().descendants().any(|node| {
            ast::GenericArgList::can_cast(node.kind()) || ast::ParamList::can_cast(node.kind())
        })
    {
        return None;
    }
    ty.path()
}

fn candidate(range: ra_ap_syntax::TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "explicit lifetimes could be elided",
    }
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Elision> {
    if let Some(implementation) = ast::Impl::cast(node.clone()) {
        return elidable_impl_lifetime(&implementation).map(Elision::Impl);
    }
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
    let mut parameters = BTreeSet::new();
    for param in generics.generic_params() {
        match param {
            ast::GenericParam::LifetimeParam(param) if param.type_bound_list().is_none() => {
                lifetimes.push(param.lifetime()?.lifetime_ident_token()?);
            },
            ast::GenericParam::TypeParam(param) => {
                parameters.insert(param.name()?.text().to_string());
            },
            ast::GenericParam::LifetimeParam(_) | ast::GenericParam::ConstParam(_) => return None,
        }
    }
    if lifetimes.is_empty() {
        return None;
    }
    let inputs = inputs(&function, &parameters)?;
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
        if output_count > 0 && inputs.direct.len() != 1 {
            return false;
        }
        occurrences.get(name) == Some(&output_count.saturating_add(2))
    })?;
    let range = first.text_range();
    if inputs.opaque && output.iter().any(|token| token.text() == first.text()) {
        return Some(Elision::Object(Object {
            range,
            path: object_path(&function)?.syntax().text_range(),
        }));
    }
    Some(Elision::Direct(candidate(range)))
}

fn elidable_impl_lifetime(implementation: &ast::Impl) -> Option<ImplElision> {
    implementation.for_token()?;
    let parameters = implementation.generic_param_list()?;
    let mut generic_params = parameters.generic_params();
    let ast::GenericParam::LifetimeParam(parameter) = generic_params.next()? else {
        return None;
    };
    if parameter.type_bound_list().is_some()
        || parameters
            .generic_params()
            .skip(1)
            .any(|param| matches!(param, ast::GenericParam::LifetimeParam(_)))
    {
        return None;
    }
    let generic_edit = if let Some(next) = generic_params.next() {
        ra_ap_syntax::TextRange::new(
            parameter.syntax().text_range().start(),
            next.syntax().text_range().start(),
        )
    } else {
        parameters.syntax().text_range()
    };
    let lifetime = parameter.lifetime()?.lifetime_ident_token()?;
    let self_type = implementation.self_ty()?;
    let ast::Type::RefType(reference) = self_type else {
        return None;
    };
    let used_lifetime = reference.lifetime()?.lifetime_ident_token()?;
    if used_lifetime.text() != lifetime.text() {
        return None;
    }
    let target = reference.ty()?;
    if matches!(target, ast::Type::RefType(_))
        || target
            .syntax()
            .descendants()
            .any(|node| ast::RefType::can_cast(node.kind()))
    {
        return None;
    }
    if implementation
        .syntax()
        .descendants()
        .any(|node| ast::MacroCall::can_cast(node.kind()) || ast::MacroType::can_cast(node.kind()))
    {
        return None;
    }
    let occurrences = implementation
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| {
            token.kind() == SyntaxKind::LIFETIME_IDENT && token.text() == lifetime.text()
        })
        .count();
    if occurrences != 2 {
        return None;
    }
    let reference = used_lifetime.text_range();
    let deletion_end = used_lifetime
        .next_token()
        .filter(|token| token.kind() == SyntaxKind::WHITESPACE)
        .map_or(reference.end(), |token| token.text_range().end());
    Some(ImplElision {
        candidate: candidate(lifetime.text_range()),
        reference,
        generic_edit,
        reference_edit: ra_ap_syntax::TextRange::new(reference.start(), deletion_end),
        message: format!(
            "the following explicit lifetimes could be elided: {}",
            lifetime.text()
        ),
    })
}

#[cfg(test)]
#[path = "tests/needless_lifetimes.rs"]
mod tests;
