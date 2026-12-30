//! Prove a written pattern can use its enclosing impl's self type.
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

fn impl_owner(pat: &ast::Pat) -> Option<ast::Impl> {
    for owner in pat.syntax().ancestors().skip(1) {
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
        _ => return None,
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
    let impl_type = impl_owner(&pat)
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
