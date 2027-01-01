//! Prove that a crate-local tuple struct and its private inherent methods have no active use.
use ra_ap_hir::{
    Adt, AsAssocItem, AssocItemContainer, GenericDef, HasVisibility as HirHasVisibility,
    HirFileId, ModuleDef, Semantics, Struct, Visibility,
};
use ra_ap_ide_db::{RootDatabase, defs::Definition as IdeDefinition};
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxNode,
    ast::{self, HasAttrs, HasGenericParams, HasName, HasVisibility as AstHasVisibility},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, expansion::Context};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn tuple_struct(source: &SourceFile, span: Span) -> Option<ast::Struct> {
    let structure = node::<ast::Struct>(source, span)?;
    (structure.attrs().next().is_none()
        && structure.visibility().is_none_or(|visibility| {
            matches!(
                visibility.syntax().text().to_string().as_str(),
                "pub" | "pub(crate)"
            )
        })
        && structure.generic_param_list().is_none()
        && structure.where_clause().is_none()
        && matches!(
        structure.field_list(),
        Some(ast::FieldList::TupleFieldList(ref fields)) if fields.fields().next().is_some()
        ))
    .then_some(structure)
}

fn same_impl_owner(
    sema: &Sema<'_>,
    node: &SyntaxNode,
    target: Struct,
) -> Result<bool, Reason> {
    let Some(implementation) = node.ancestors().find_map(ast::Impl::cast) else {
        return Ok(false);
    };
    let implementation = sema.to_def(&implementation).ok_or(Reason::Unresolved)?;
    Ok(implementation.self_ty(sema.db).as_adt() == Some(Adt::Struct(target)))
}

fn no_active_uses(
    sema: &Sema<'_>,
    definition: IdeDefinition<'_>,
    target: Struct,
    source: &SourceFile,
    span: Span,
) -> Result<bool, Reason> {
    let current_file = sema.original_range(source.syntax()).file_id;
    let range = ra_ap_syntax::TextRange::new(span.start.into(), span.end.into());
    for (file, references) in definition.usages(sema).all() {
        for reference in references {
            if file.file_id(sema.db) == current_file && reference.range == range {
                continue;
            }
            let Some(node) = reference.name.syntax().into_node() else {
                return Err(Reason::Unresolved);
            };
            if matches!(sema.hir_file_for(&node), HirFileId::MacroFile(_)) {
                return Err(Reason::Unresolved);
            }
            if !same_impl_owner(sema, &node, target)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn struct_is_dormant(
    sema: &Sema<'_>,
    context: &Context<'_>,
    source: &SourceFile,
    span: Span,
    structure: Struct,
) -> Result<bool, Reason> {
    let db = sema.db;
    if GenericDef::Adt(Adt::Struct(structure)).params(db).len() != 0 {
        return Ok(false);
    }
    let module = structure.module(db);
    let krate = module.krate(db);
    if structure.visibility(db) == Visibility::Public
        && context.exported.borrow_mut().contains(
            sema,
            krate,
            ModuleDef::Adt(Adt::Struct(structure)),
        )
    {
        return Ok(false);
    }
    no_active_uses(
        sema,
        IdeDefinition::Adt(Adt::Struct(structure)),
        structure,
        source,
        span,
    )
}

fn inherent_method(
    sema: &Sema<'_>,
    context: &Context<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<bool, Reason> {
    let method = node::<ast::Fn>(source, span).ok_or(Reason::NoNode)?;
    if method.attrs().next().is_some() || method.visibility().is_some() {
        return Ok(false);
    }
    let function = sema.to_def(&method).ok_or(Reason::Unresolved)?;
    if !GenericDef::Function(function).params(sema.db).is_empty() {
        return Ok(false);
    }
    let associated = function.as_assoc_item(sema.db).ok_or(Reason::Unresolved)?;
    let AssocItemContainer::Impl(implementation) = associated.container(sema.db) else {
        return Err(Reason::Unresolved);
    };
    if implementation.trait_(sema.db).is_some() {
        return Ok(false);
    }
    let Some(Adt::Struct(structure)) = implementation.self_ty(sema.db).as_adt() else {
        return Ok(false);
    };
    let structure_source = sema.source(structure).ok_or(Reason::Unresolved)?.value;
    let method_file = sema.original_range(source.syntax()).file_id;
    let structure_file = sema.original_range(structure_source.syntax()).file_id;
    if structure_source.generic_param_list().is_some()
        || structure_source.attrs().next().is_some()
        || structure_source.visibility().is_some_and(|visibility| {
            !matches!(
                visibility.syntax().text().to_string().as_str(),
                "pub" | "pub(crate)"
            )
        })
        || structure_source.where_clause().is_some()
        || method_file != structure_file
        || !matches!(
            structure_source.field_list(),
            Some(ast::FieldList::TupleFieldList(ref fields)) if fields.fields().next().is_some()
        )
        || !struct_is_dormant(
            sema,
            context,
            source,
            {
                let range = structure_source
                    .name()
                    .ok_or(Reason::NoNode)?
                    .syntax()
                    .text_range();
                Span {
                    start: range.start().into(),
                    end: range.end().into(),
                }
            },
            structure,
        )?
    {
        return Ok(false);
    }
    no_active_uses(sema, IdeDefinition::Function(function), structure, source, span)
}

pub(crate) fn of(
    sema: &Sema<'_>,
    context: &Context<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    if let Some(written) = tuple_struct(source, span) {
        let structure = sema.to_def(&written).ok_or(Reason::Unresolved)?;
        if written.generic_param_list().is_some() || written.where_clause().is_some() {
            return Ok(Answer::Holds(false));
        }
        return struct_is_dormant(sema, context, source, span, structure).map(Answer::Holds);
    }
    inherent_method(sema, context, source, span).map(Answer::Holds)
}
