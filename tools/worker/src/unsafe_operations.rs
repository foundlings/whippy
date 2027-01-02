use std::collections::HashSet;
use ra_ap_hir::{ModuleDef, Semantics, Variant};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let block = crate::answer::node::<ast::BlockExpr>(source, span).ok_or(Reason::NoNode)?;
    if block.unsafe_token().is_none() {
        return Err(Reason::NoNode);
    }
    let expression = ra_ap_syntax::ast::Expr::from(block.clone());
    let info = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?;
    if info.original.contains_unknown() {
        return Err(Reason::UnknownType);
    }

    let nested_blocks = block
        .syntax()
        .descendants()
        .filter_map(ast::BlockExpr::cast)
        .filter(|nested| nested.unsafe_token().is_some() && nested.syntax() != block.syntax())
        .map(|nested| nested.syntax().text_range())
        .collect::<Vec<_>>();
    let mut referenced_calls = HashSet::new();
    let mut assembly = HashSet::new();
    let mut projections = Vec::new();
    for node in block.syntax().descendants() {
        if nested_blocks
            .iter()
            .any(|range| range.contains_range(node.text_range()))
        {
            continue;
        }
        if let Some(call) = ast::CallExpr::cast(node.clone()) {
            let callee = call.expr().ok_or(Reason::NoNode)?;
            if referenced_unsafe_parameter(sema, &callee) {
                referenced_calls.insert(call.syntax().text_range());
                continue;
            }
            if sema.resolve_expr_as_callable(&callee).is_none() {
                sema.type_of_expr(&callee)
                    .ok_or(Reason::UnknownType)?
                    .original
                    .strip_references()
                    .as_callable(sema.db)
                    .ok_or(Reason::Unresolved)?;
            }
        }
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
        }
        if let Some(reference) = ast::RefExpr::cast(node.clone())
            && reference.raw_token().is_some()
            && matches!(reference.expr(), Some(ast::Expr::FieldExpr(_)))
        {
            let field = reference.expr().ok_or(Reason::NoNode)?;
            let Some(base_range) = raw_struct_field_base(sema, &field)? else {
                return Err(Reason::Unresolved);
            };
            projections.push(field.syntax().text_range());
            referenced_calls.insert(base_range);
        }
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            if crate::unsafe_assembly::matches(sema, &call)? {
                assembly.insert(call.syntax().text_range());
            } else {
                crate::unsafe_arguments::validate(sema, &call)?;
            }
        }
        if ast::AsmExpr::can_cast(node.kind()) {
            return Err(Reason::Unresolved);
        }
    }
    // Expansion offsets are local to their virtual files. Count supported macros
    // by caller ranges above, so repeated arguments cannot inflate the count.
    let file = sema.hir_file_for(source.syntax());
    let operations = sema.get_unsafe_ops_for_unsafe_block(block);
    for operation in operations
        .iter()
        .filter(|operation| operation.file_id != file)
    {
        let root = sema.parse_or_expand(operation.file_id);
        let node = operation
            .value
            .syntax_node_ptr()
            .try_to_node(&root)
            .ok_or(Reason::NoNode)?;
        // rust-analyzer maps the synthetic asm expression to the argument
        // token tree, which lies inside the already counted invocation.
        if ast::AsmExpr::can_cast(node.kind()) {
            let origin = sema.original_range(&node);
            if ra_ap_hir::HirFileId::FileId(origin.file_id) == file
                && assembly
                    .iter()
                    .any(|call| call.contains_range(origin.range))
            {
                continue;
            }
            return Err(Reason::Unresolved);
        }
        let range = crate::unsafe_arguments::written(sema, file, &node)?;
        if !nested_blocks
            .iter()
            .any(|nested| nested.contains_range(range))
        {
            referenced_calls.insert(range);
        }
    }
    let count = operations
        .iter()
        .filter(|operation| operation.file_id == file)
        .filter(|operation| {
            let range = operation.value.text_range();
            !projections
                .iter()
                .any(|projection| projection.contains_range(range))
                && !nested_blocks
                    .iter()
                    .any(|nested| nested.contains_range(range))
        })
        .map(|operation| operation.value.text_range())
        .chain(assembly)
        .chain(referenced_calls)
        .collect::<HashSet<_>>()
        .len();
    Ok(Answer::UnsafeOperations(count))
}

/// Return the range of the explicit unsafe base for a resolved struct projection.
/// The caller replaces HIR entries inside the projection with this one base.
fn raw_struct_field_base(
    sema: &Semantics<'_, RootDatabase>,
    expression: &ast::Expr,
) -> Result<Option<TextRange>, Reason> {
    let mut cursor = expression.clone();
    while let ast::Expr::FieldExpr(field) = cursor {
        let resolved = sema
            .resolve_field(&field)
            .and_then(|member| member.left())
            .ok_or(Reason::Unresolved)?;
        if !matches!(resolved.parent_def(sema.db), Variant::Struct(_)) {
            return Ok(None);
        }
        let receiver = field.expr().ok_or(Reason::NoNode)?;
        if sema
            .expr_adjustments(&receiver)
            .is_some_and(|steps| !steps.is_empty())
        {
            return Ok(None);
        }
        cursor = crate::vector::unparen(receiver).ok_or(Reason::NoNode)?;
    }
    let base_range = cursor.syntax().text_range();
    match cursor {
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            let operand = prefix.expr().ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&operand)
                .ok_or(Reason::UnknownType)?
                .original;
            if ty.is_raw_ptr() && matches!(operand, ast::Expr::PathExpr(_)) {
                Ok(Some(base_range))
            } else {
                Ok(None)
            }
        },
        ast::Expr::PathExpr(path) => {
            let resolution = sema.resolve_path(&path.path().ok_or(Reason::NoNode)?);
            match resolution {
                Some(ra_ap_hir::PathResolution::Def(ModuleDef::Static(item)))
                    if item.is_mut(sema.db) =>
                {
                    Ok(Some(base_range))
                },
                Some(_) => Ok(None),
                None => Err(Reason::Unresolved),
            }
        },
        _ => Ok(None),
    }
}

// HIR may omit the call when a function pointer requires a reference adjustment.
fn referenced_unsafe_parameter(sema: &Semantics<'_, RootDatabase>, callee: &ast::Expr) -> bool {
    let ast::Expr::PathExpr(path) = callee else {
        return false;
    };
    let Some(ra_ap_hir::PathResolution::Local(local)) =
        path.path().and_then(|path| sema.resolve_path(&path))
    else {
        return false;
    };
    if !local.is_param(sema.db) {
        return false;
    }
    let mut sources = local.sources(sema.db).into_iter();
    let Some(binding) = sources.next().and_then(|source| source.into_ident_pat()) else {
        return false;
    };
    if sources.next().is_some() {
        return false;
    }
    let Some(ast::Type::RefType(reference)) = binding
        .syntax()
        .parent()
        .and_then(ast::Param::cast)
        .and_then(|param| param.ty())
    else {
        return false;
    };
    matches!(reference.ty(), Some(ast::Type::FnPtrType(pointer)) if pointer.unsafe_token().is_some())
}
