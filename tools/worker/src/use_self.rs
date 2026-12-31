//! Prove a written site can use its enclosing impl's self type.
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{Adt, ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasName};
use whippy_evidence::{Answer, Reason, Span};

fn pattern_span(range: ra_ap_syntax::TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

pub(crate) fn impl_owner(node: &ra_ap_syntax::SyntaxNode) -> Option<ast::Impl> {
    for owner in node.ancestors().skip(1) {
        if let Some(implementation) = ast::Impl::cast(owner.clone()) {
            return Some(implementation);
        }
        if ast::Item::can_cast(owner.kind())
            && !owner
                .parent()
                .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()))
        {
            return None;
        }
    }
    None
}

fn constructor(sema: &Sema<'_>, pat: &ast::Pat) -> Option<(Adt, Span)> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only patterns with a path name a self type"
    )]
    let path = match pat {
        ast::Pat::PathPat(path) => path.path(),
        ast::Pat::TupleStructPat(tuple) => tuple.path(),
        ast::Pat::RecordPat(record) => record.path(),
        ast::Pat::IdentPat(ident) => {
            let Some(ModuleDef::Adt(adt @ Adt::Struct(_))) = sema.resolve_bind_pat_to_const(ident)
            else {
                return None;
            };
            return Some((adt, pattern_span(ident.name()?.syntax().text_range())));
        },
        _ => return None,
    }?;
    let PathResolution::Def(definition) = sema.resolve_path(&path)? else {
        return None;
    };
    let (adt, replaced) = match definition {
        ModuleDef::Adt(adt @ Adt::Struct(_)) => (adt, path),
        ModuleDef::EnumVariant(variant) => {
            (Adt::Enum(variant.parent_enum(sema.db)), path.qualifier()?)
        },
        ModuleDef::Module(_)
        | ModuleDef::Function(_)
        | ModuleDef::Adt(_)
        | ModuleDef::Const(_)
        | ModuleDef::Static(_)
        | ModuleDef::Trait(_)
        | ModuleDef::TypeAlias(_)
        | ModuleDef::BuiltinType(_)
        | ModuleDef::Macro(_) => return None,
    };
    if replaced
        .as_single_name_ref()
        .is_some_and(|name| name.text() == "Self")
        || replaced.syntax().text() == "Self"
    {
        return None;
    }
    Some((adt, pattern_span(replaced.syntax().text_range())))
}

pub(crate) fn pattern(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let pat = node::<ast::Pat>(source, span).ok_or(Reason::NoNode)?;
    let Some((adt, replaced)) = constructor(sema, &pat) else {
        return Ok(Answer::Spans(Vec::new()));
    };
    let impl_type = impl_owner(pat.syntax())
        .and_then(|owner| owner.self_ty())
        .ok_or(Reason::NoNode)?;
    let receiver = sema.resolve_type(&impl_type).ok_or(Reason::UnknownType)?;
    let matched = sema.type_of_pat(&pat).ok_or(Reason::UnknownType)?.original;
    let matched = matched.strip_references();
    if matched.contains_unknown() || receiver.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Spans(
        (receiver.as_adt() == Some(adt) && receiver == matched)
            .then_some(replaced)
            .into_iter()
            .collect(),
    ))
}

pub(crate) fn compatible_lifetimes(sema: &Sema<'_>, left: &ast::Type, right: &ast::Type) -> bool {
    let lifetimes = |ty: &ast::Type| ty.syntax().descendants().filter_map(ast::Lifetime::cast);
    let mut left = lifetimes(left);
    let mut right = lifetimes(right);
    loop {
        match (left.next(), right.next()) {
            (None, None) => return true,
            (Some(a), Some(b)) if a.text() == b.text() => {
                if a.text() != "'static" {
                    let Some(parameter) = sema.resolve_lifetime_param(&a) else {
                        return false;
                    };
                    if sema.resolve_lifetime_param(&b) != Some(parameter) {
                        return false;
                    }
                }
            },
            _ => return false,
        }
    }
}

pub(crate) fn signature_type(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let owner = impl_owner(written.syntax()).ok_or(Reason::NoNode)?;
    let impl_type = owner.self_ty().ok_or(Reason::NoNode)?;
    if owner.trait_().is_some() || !compatible_lifetimes(sema, &written, &impl_type) {
        return Ok(Answer::Spans(Vec::new()));
    }
    // An opaque return type captures its own lifetime parameters. A named
    // region inside its bounds does not establish identity with the impl.
    let opaque_capture = written
        .syntax()
        .ancestors()
        .take_while(|node| !ast::Fn::can_cast(node.kind()))
        .any(|node| ast::ImplTraitType::can_cast(node.kind()))
        && written
            .syntax()
            .descendants()
            .filter_map(ast::Lifetime::cast)
            .any(|lifetime| lifetime.text() != "'static");
    if opaque_capture {
        return Ok(Answer::Spans(Vec::new()));
    }
    let written = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    let receiver = sema.resolve_type(&impl_type).ok_or(Reason::UnknownType)?;
    if written.contains_unknown() || receiver.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Spans(
        (receiver.as_adt().is_some() && receiver == written)
            .then_some(span)
            .into_iter()
            .collect(),
    ))
}
