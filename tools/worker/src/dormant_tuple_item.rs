//! Prove that a crate-local tuple struct and its private inherent methods have no active use.
use ra_ap_hir::{
    Adt, AsAssocItem, AssocItemContainer, GenericDef, HasVisibility as HirHasVisibility, HirFileId,
    MacroKind, ModuleDef, Semantics, Struct, Visibility,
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
    let name = node::<ast::Name>(source, span)?;
    let structure = ast::Struct::cast(name.syntax().parent()?)?;
    (structure.visibility().is_none_or(|visibility| {
        matches!(
            visibility.syntax().text().to_string().as_str(),
            "pub" | "pub(crate)"
        )
    }) && structure.generic_param_list().is_none()
        && structure.where_clause().is_none()
        && matches!(
        structure.field_list(),
        Some(ast::FieldList::TupleFieldList(ref fields)) if fields.fields().next().is_some()
        ))
    .then_some(structure)
}

fn same_impl_owner(sema: &Sema<'_>, node: &SyntaxNode, target: Struct) -> Result<bool, Reason> {
    let Some(implementation) = node.ancestors().find_map(ast::Impl::cast) else {
        return Ok(false);
    };
    let implementation = sema.to_def(&implementation).ok_or(Reason::Unresolved)?;
    Ok(implementation.self_ty(sema.db).as_adt() == Some(Adt::Struct(target)))
}

fn cfg_disabled(sema: &Sema<'_>, node: &SyntaxNode, target: Struct) -> bool {
    let cfg = target.module(sema.db).krate(sema.db).cfg(sema.db);
    node.ancestors()
        .filter_map(ast::AnyHasAttrs::cast)
        .any(|owner| {
            ra_ap_hir_expand::attrs::collect_item_tree_attrs(
                &owner,
                || cfg,
                |_, _| std::ops::ControlFlow::<std::convert::Infallible>::Continue(()),
            )
            .is_some()
        })
}

fn supported_derives(sema: &Sema<'_>, structure: &ast::Struct) -> Result<bool, Reason> {
    for attribute in structure.attrs() {
        match attribute.simple_name().as_deref() {
            Some("doc") => {},
            Some("derive") => {
                for (_, item) in crate::derives::written_entries(sema, &attribute)? {
                    let item = item.ok_or(Reason::Unresolved)?;
                    if item.kind(sema.db) != MacroKind::DeriveBuiltIn
                        || !matches!(item.name(sema.db).as_str(), "Clone" | "Copy" | "Debug")
                    {
                        return Ok(false);
                    }
                }
            },
            _ => return Ok(false),
        }
    }
    Ok(true)
}

fn same_derive_owner(sema: &Sema<'_>, file: HirFileId, target: Struct) -> Result<bool, Reason> {
    let attr = file
        .as_builtin_derive_attr_node(sema.db)
        .ok_or(Reason::Unresolved)?;
    let owner = attr
        .value
        .syntax()
        .parent()
        .and_then(ast::Struct::cast)
        .ok_or(Reason::Unresolved)?;
    let owner = sema.to_def(&owner).ok_or(Reason::Unresolved)?;
    Ok(owner == target)
}

enum Uses {
    Active,
    InternalOnly,
    CfgDisabled,
}

fn uses<'db>(
    sema: &Sema<'db>,
    definition: IdeDefinition<'db>,
    target: Struct,
    source: &SourceFile,
    span: Span,
) -> Result<Uses, Reason> {
    let current_file = sema.original_range(source.syntax()).file_id;
    let range = ra_ap_syntax::TextRange::new(span.start.into(), span.end.into());
    let mut result = Ok(Uses::InternalOnly);
    definition.usages(sema).search(&mut |file, reference| {
        if file == current_file && reference.range == range {
            return false;
        }
        let internal = match reference.name.syntax().into_node() {
            Some(node) => match sema.hir_file_for(&node) {
                file @ HirFileId::MacroFile(_) => same_derive_owner(sema, file, target),
                HirFileId::FileId(_) if cfg_disabled(sema, &node, target) => {
                    result = Ok(Uses::CfgDisabled);
                    return false;
                },
                HirFileId::FileId(_) => same_impl_owner(sema, &node, target),
            },
            None => Err(Reason::Unresolved),
        };
        match internal {
            Ok(true) => false,
            Ok(false) => {
                result = Ok(Uses::Active);
                true
            },
            Err(reason) => {
                result = Err(reason);
                true
            },
        }
    });
    result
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
    let references = uses(
        sema,
        IdeDefinition::Adt(Adt::Struct(structure)),
        structure,
        source,
        span,
    )?;
    Ok(matches!(references, Uses::CfgDisabled))
}

fn inherent_method(
    sema: &Sema<'_>,
    context: &Context<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<bool, Reason> {
    let name = node::<ast::Name>(source, span).ok_or(Reason::NoNode)?;
    let method = name
        .syntax()
        .parent()
        .and_then(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    if method.visibility().is_some()
        || !method
            .attrs()
            .all(|attr| matches!(attr.simple_name().as_deref(), Some("doc" | "inline")))
    {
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
        || !supported_derives(sema, &structure_source)?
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
    let references = uses(
        sema,
        IdeDefinition::Function(function),
        structure,
        source,
        span,
    )?;
    Ok(!matches!(references, Uses::Active))
}

pub(crate) fn of(
    sema: &Sema<'_>,
    context: &Context<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    if let Some(written) = tuple_struct(source, span) {
        let structure = sema.to_def(&written).ok_or(Reason::Unresolved)?;
        if !supported_derives(sema, &written)? {
            return Ok(Answer::Holds(false));
        }
        return struct_is_dormant(sema, context, source, span, structure).map(Answer::Holds);
    }
    inherent_method(sema, context, source, span).map(Answer::Holds)
}
