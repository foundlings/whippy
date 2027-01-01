//! Resolution for direct iterator transformations and standard map containers.
use crate::{answer::node, definition};
use ra_ap_hir::{
    Adt, CallableKind, Function, Local, ModuleDef, PathResolution, Semantics, StructKind, Type,
    Variant,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasArgList, HasGenericArgs, HasName, RangeItem},
};
use whippy_evidence::{Answer, Definition, IteratorMap, Origin, Owner, Reason, Span};

pub(crate) type Sema<'a> = Semantics<'a, RootDatabase>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Container {
    Iterator,
    Option,
    Result,
}

pub(crate) fn method_owner(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
) -> Result<Option<Container>, Reason> {
    let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    if definition::builtin_trait_method(sema.db, function, "iter::traits::iterator::Iterator")
        && function.module(sema.db).krate(sema.db).is_builtin(sema.db)
    {
        return Ok(Some(Container::Iterator));
    }
    let Some(Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        ..
    }) = definition::method(sema, call)
    else {
        return Ok(None);
    };
    Ok(match path.as_str() {
        "option::Option" => Some(Container::Option),
        "result::Result" => Some(Container::Result),
        _ => None,
    })
}

pub(crate) fn canonical_type(sema: &Sema<'_>, ty: &Type<'_>, path: &str) -> bool {
    ty.as_adt().is_some_and(|adt| {
        definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() == Some(path)
    })
}

pub(crate) fn bare(mut expr: ast::Expr) -> Result<ast::Expr, Reason> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expr)
}

pub(crate) fn argument(call: &ast::MethodCallExpr) -> Result<ast::Expr, Reason> {
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    let arg = args.next().ok_or(Reason::NoNode)?;
    if args.next().is_some() {
        return Err(Reason::NoNode);
    }
    bare(arg)
}

pub(crate) fn one_parameter(closure: &ast::ClosureExpr) -> Result<ast::Param, Reason> {
    let params = closure.param_list().ok_or(Reason::NoNode)?;
    let mut params = params.params();
    let param = params.next().ok_or(Reason::NoNode)?;
    if params.next().is_some() {
        return Err(Reason::NoNode);
    }
    Ok(param)
}

pub(crate) fn written_path(expr: &ast::Expr) -> Option<ast::Path> {
    let ast::Expr::PathExpr(expr) = expr else {
        return None;
    };
    expr.path()
}

pub(crate) fn local_of<'db>(
    sema: &Sema<'db>,
    expr: &ast::Expr,
) -> Result<Option<Local<'db>>, Reason> {
    let Some(path) = written_path(expr) else {
        return Ok(None);
    };
    if let PathResolution::Local(local) = sema.resolve_path(&path).ok_or(Reason::Unresolved)? {
        Ok(Some(local))
    } else {
        Ok(None)
    }
}

pub(crate) fn function_of(sema: &Sema<'_>, expr: &ast::Expr) -> Result<Option<Function>, Reason> {
    let Some(path) = written_path(expr) else {
        return Ok(None);
    };
    if let PathResolution::Def(ModuleDef::Function(function)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    {
        Ok(Some(function))
    } else {
        Ok(None)
    }
}

pub(crate) fn ordinary_binding(pat: ast::Pat) -> Option<ast::IdentPat> {
    let ast::Pat::IdentPat(pat) = pat else {
        return None;
    };
    (pat.pat().is_none() && pat.ref_token().is_none() && pat.mut_token().is_none()).then_some(pat)
}

fn sole_return(block: &ast::BlockExpr) -> Option<ast::Expr> {
    let mut statements = block.statements();
    let ast::Stmt::ExprStmt(statement) = statements.next()? else {
        return None;
    };
    let ast::Expr::ReturnExpr(ret) = statement.expr()? else {
        return None;
    };
    if statements.next().is_some() {
        return None;
    }
    ret.expr()
}

/// Peel only empty plain blocks. Effectful statements belong to the callback.
pub(crate) fn simple_tail(mut expr: ast::Expr, allow_return: bool) -> Result<ast::Expr, Reason> {
    loop {
        expr = bare(expr)?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only plain block and return wrappers are peeled"
        )]
        match expr {
            ast::Expr::BlockExpr(ref block)
                if block.modifier().is_none() && block.statements().next().is_none() =>
            {
                let Some(tail) = block.tail_expr() else {
                    return Ok(expr);
                };
                expr = tail;
            },
            ast::Expr::BlockExpr(ref block)
                if allow_return && block.modifier().is_none() && block.tail_expr().is_none() =>
            {
                let Some(value) = sole_return(block) else {
                    return Ok(expr);
                };
                expr = value;
            },
            ast::Expr::ReturnExpr(ret) if allow_return => {
                expr = ret.expr().ok_or(Reason::NoNode)?
            },
            _ => return Ok(expr),
        }
    }
}

pub(crate) fn resolved_type<'db>(sema: &Sema<'db>, expr: &ast::Expr) -> Result<Type<'db>, Reason> {
    let ty = sema.type_of_expr(expr).ok_or(Reason::UnknownType)?.original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(ty)
}

fn reconstructs(
    sema: &Sema<'_>,
    pattern: ast::Pat,
    value: ast::Expr,
    allow_structs: bool,
) -> Result<bool, Reason> {
    let value = bare(value)?;
    let (patterns, values): (Vec<_>, Vec<_>) = match (&pattern, &value) {
        (ast::Pat::TuplePat(pattern), ast::Expr::TupleExpr(tuple)) => {
            (pattern.fields().collect(), tuple.fields().collect())
        },
        (ast::Pat::SlicePat(pattern), ast::Expr::ArrayExpr(array)) => {
            let ast::ArrayExprKind::ElementList(elements) = array.kind() else {
                return Ok(false);
            };
            (pattern.pats().collect(), elements.collect())
        },
        (ast::Pat::RecordPat(fields), ast::Expr::RecordExpr(record)) => {
            return Ok(allow_structs
                && reconstructs_record(sema, fields.clone(), record.clone())?
                && same_reconstruction_type(sema, &pattern, &value)?);
        },
        (ast::Pat::TupleStructPat(fields), ast::Expr::CallExpr(call)) => {
            return Ok(allow_structs
                && reconstructs_tuple_struct(sema, fields.clone(), call.clone())?
                && same_reconstruction_type(sema, &pattern, &value)?);
        },
        _ => {
            let ast::Pat::IdentPat(binding) = pattern else {
                return Ok(false);
            };
            if binding.pat().is_some() || binding.ref_token().is_some() {
                return Ok(false);
            }
            let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
            if local_of(sema, &value)? != Some(local) {
                return Ok(false);
            }
            return Ok(!sema
                .type_of_expr(&value)
                .ok_or(Reason::UnknownType)?
                .has_adjustment());
        },
    };
    let input = sema
        .type_of_pat(&pattern)
        .ok_or(Reason::UnknownType)?
        .original;
    if input != resolved_type(sema, &value)? || patterns.len() != values.len() {
        return Ok(false);
    }
    for (pattern, value) in patterns.into_iter().zip(values) {
        if !reconstructs(sema, pattern, value, allow_structs)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn same_reconstruction_type(
    sema: &Sema<'_>,
    pattern: &ast::Pat,
    value: &ast::Expr,
) -> Result<bool, Reason> {
    let input = sema
        .type_of_pat(pattern)
        .ok_or(Reason::UnknownType)?
        .original;
    if input.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(input == resolved_type(sema, value)?)
}

fn reconstructs_record(
    sema: &Sema<'_>,
    pattern: ast::RecordPat,
    record: ast::RecordExpr,
) -> Result<bool, Reason> {
    let pattern_path = pattern.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&pattern_path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Adt(Adt::Struct(pattern_struct))) = resolution else {
        return Ok(false);
    };
    let Some(Variant::Struct(record_struct)) = sema.resolve_variant(record.clone()) else {
        return Err(Reason::Unresolved);
    };
    if pattern_struct != record_struct || pattern_struct.kind(sema.db) != StructKind::Record {
        return Ok(false);
    }
    let Some(pattern_fields) = pattern.record_pat_field_list() else {
        return Ok(false);
    };
    let Some(record_fields) = record.record_expr_field_list() else {
        return Ok(false);
    };
    if pattern_fields.rest_pat().is_some() || record_fields.spread().is_some() {
        return Ok(false);
    }
    let patterns: Vec<_> = pattern_fields.fields().collect();
    let values: Vec<_> = record_fields.fields().collect();
    let declared = pattern_struct.fields(sema.db);
    if patterns.len() != declared.len() || values.len() != declared.len() {
        return Ok(false);
    }

    let mut values_by_field = std::collections::HashMap::with_capacity(values.len());
    for value in &values {
        let (field, shorthand_local, _) =
            sema.resolve_record_field(value).ok_or(Reason::Unresolved)?;
        if values_by_field
            .insert(field, (value, shorthand_local))
            .is_some()
        {
            return Ok(false);
        }
    }

    for field_pattern in patterns {
        let (declared_field, _) = sema
            .resolve_record_pat_field(&field_pattern)
            .ok_or(Reason::Unresolved)?;
        let Some((field_value, shorthand_local)) = values_by_field.remove(&declared_field) else {
            return Ok(false);
        };
        if !record_field_is_binding(sema, &field_pattern, field_value, shorthand_local)? {
            return Ok(false);
        }
    }
    Ok(values_by_field.is_empty())
}

fn record_field_is_binding(
    sema: &Sema<'_>,
    pattern: &ast::RecordPatField,
    value: &ast::RecordExprField,
    shorthand_local: Option<ra_ap_hir::Local<'_>>,
) -> Result<bool, Reason> {
    let Some(ast::Pat::IdentPat(binding)) = pattern.pat() else {
        return Ok(false);
    };
    if binding.pat().is_some() || binding.ref_token().is_some() {
        return Ok(false);
    }
    let pattern_local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let value_local = if let Some(expression) = value.expr() {
        let expression = bare(expression)?;
        let Some(local) = local_of(sema, &expression)? else {
            return Ok(false);
        };
        let info = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?;
        if info.has_adjustment() {
            return Ok(false);
        }
        local
    } else if let Some(local) = shorthand_local {
        local
    } else {
        return Ok(false);
    };
    Ok(pattern_local == value_local && !value_local.is_ref(sema.db))
}

fn reconstructs_tuple_struct(
    sema: &Sema<'_>,
    pattern: ast::TupleStructPat,
    call: ast::CallExpr,
) -> Result<bool, Reason> {
    let pattern_path = pattern.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&pattern_path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Adt(Adt::Struct(pattern_struct))) = resolution else {
        return Ok(false);
    };
    let callee = call.expr().ok_or(Reason::NoNode)?;
    let Some(callable) = sema.resolve_expr_as_callable(&callee) else {
        return Err(Reason::Unresolved);
    };
    let CallableKind::TupleStruct(call_struct) = callable.kind() else {
        return Ok(false);
    };
    if pattern_struct != call_struct || pattern_struct.kind(sema.db) != StructKind::Tuple {
        return Ok(false);
    }
    let patterns: Vec<_> = pattern.fields().collect();
    let values: Vec<_> = call.arg_list().ok_or(Reason::NoNode)?.args().collect();
    let declared = pattern_struct.fields(sema.db);
    if patterns.len() != declared.len() || values.len() != declared.len() {
        return Ok(false);
    }
    for (pattern, value) in patterns.into_iter().zip(values) {
        if !matches!(&pattern, ast::Pat::IdentPat(binding)
            if binding.pat().is_none() && binding.ref_token().is_none())
            || !reconstructs(sema, pattern, value, false)?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn identity(
    sema: &Sema<'_>,
    expr: &ast::Expr,
    allow_annotations: bool,
    allow_structs: bool,
) -> Result<bool, Reason> {
    if let ast::Expr::ClosureExpr(closure) = expr {
        let param = one_parameter(closure)?;
        if !allow_annotations
            && param
                .ty()
                .is_some_and(|ty| !matches!(ty, ast::Type::InferType(_)))
        {
            return Ok(false);
        }
        let body = simple_tail(closure.body().ok_or(Reason::NoNode)?, true)?;
        let pattern = param.pat().ok_or(Reason::NoNode)?;
        let root_struct = allow_structs
            && matches!(
                (&pattern, &body),
                (ast::Pat::RecordPat(_), ast::Expr::RecordExpr(_))
                    | (ast::Pat::TupleStructPat(_), ast::Expr::CallExpr(_))
            );
        return reconstructs(sema, pattern, body, root_struct);
    }
    let Some(path) = written_path(expr) else {
        return Ok(false);
    };
    if !allow_annotations
        && path
            .segments()
            .any(|segment| segment.generic_arg_list().is_some())
    {
        return Ok(false);
    }
    Ok(function_of(sema, expr)?.is_some_and(|function| {
        definition::builtin_path(sema.db, ModuleDef::Function(function)).as_deref()
            == Some("convert::identity")
    }))
}

pub(crate) fn mapped_receiver(
    call: &ast::MethodCallExpr,
) -> Result<Option<ast::MethodCallExpr>, Reason> {
    let receiver = bare(call.receiver().ok_or(Reason::NoNode)?)?;
    let ast::Expr::MethodCallExpr(map) = receiver else {
        return Ok(None);
    };
    Ok((map.name_ref().ok_or(Reason::NoNode)?.text() == "map").then_some(map))
}

fn directly_empty_array(call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let receiver = bare(call.receiver().ok_or(Reason::NoNode)?)?;
    let ast::Expr::MethodCallExpr(inner) = receiver else {
        return Ok(false);
    };
    let receiver = bare(inner.receiver().ok_or(Reason::NoNode)?)?;
    Ok(matches!(receiver, ast::Expr::ArrayExpr(array)
        if matches!(array.kind(), ast::ArrayExprKind::ElementList(items) if items.clone().next().is_none())))
}

fn boolean_then(sema: &Sema<'_>, callback: ast::Expr) -> Result<bool, Reason> {
    let ast::Expr::ClosureExpr(closure) = callback else {
        return Ok(false);
    };
    let param = one_parameter(&closure)?.pat().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_pat(&param)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !ty.is_copy(sema.db) {
        return Ok(false);
    }
    let body = simple_tail(closure.body().ok_or(Reason::NoNode)?, false)?;
    let ast::Expr::MethodCallExpr(then) = body else {
        return Ok(false);
    };
    let method = sema.resolve_method_call(&then).ok_or(Reason::Unresolved)?;
    Ok(crate::standard_item::builtin_bool_then(
        sema,
        &then,
        method,
        whippy_evidence::StandardItem::BoolThen,
    )? && matches!(argument(&then)?, ast::Expr::ClosureExpr(_)))
}

pub(crate) fn receiver_call(
    call: &ast::MethodCallExpr,
) -> Result<Option<ast::MethodCallExpr>, Reason> {
    let receiver = bare(call.receiver().ok_or(Reason::NoNode)?)?;
    Ok(ast::MethodCallExpr::cast(receiver.syntax().clone()))
}

fn collection_path(sema: &Sema<'_>, expression: &ast::Expr) -> Result<Option<String>, Reason> {
    let ty = resolved_type(sema, expression)?.strip_references();
    let Some(adt) = ty.as_adt() else {
        return Ok(None);
    };
    Ok(definition::builtin_path(sema.db, ModuleDef::Adt(adt)))
}

fn collection_count(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(iter) = receiver_call(call)? else {
        return Ok(false);
    };
    if !matches!(
        iter.name_ref()
            .as_ref()
            .map(ra_ap_syntax::ast::NameRef::text),
        Some("iter" | "iter_mut" | "into_iter" | "values" | "values_mut" | "keys")
    ) {
        return Ok(false);
    }
    let source = iter.receiver().ok_or(Reason::NoNode)?;
    let source_type = resolved_type(sema, &source)?.strip_references();
    if source_type.is_slice()
        || source_type.as_adt().is_some_and(|adt| {
            definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() == Some("boxed::Box")
                && source_type.type_arguments().any(|inner| inner.is_slice())
        })
    {
        return Ok(true);
    }
    Ok(matches!(
        collection_path(sema, &source)?.as_deref(),
        Some(
            "vec::Vec"
                | "collections::vec_deque::VecDeque"
                | "collections::linked_list::LinkedList"
                | "collections::binary_heap::BinaryHeap"
                | "collections::hash::map::HashMap"
                | "collections::hash::set::HashSet"
                | "collections::btree::map::BTreeMap"
                | "collections::btree::set::BTreeSet"
        )
    ))
}

fn infinite_consumer(
    sema: &Sema<'_>,
    source: &SourceFile,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    let Some(name) = call.name_ref().map(|name| name.text().to_string()) else {
        return Ok(false);
    };
    if owner != Some(Container::Iterator)
        || !matches!(
            name.as_str(),
            "count"
                | "fold"
                | "for_each"
                | "partition"
                | "max"
                | "max_by"
                | "max_by_key"
                | "min"
                | "min_by"
                | "min_by_key"
                | "sum"
                | "product"
                | "last"
                | "collect"
        )
    {
        return Ok(false);
    }
    if name == "collect" {
        let ty = resolved_type(sema, &ast::Expr::MethodCallExpr(call.clone()))?;
        let Some(adt) = ty.as_adt() else {
            return Ok(false);
        };
        if !matches!(
            definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref(),
            Some(
                "collections::binary_heap::BinaryHeap"
                    | "collections::btree::map::BTreeMap"
                    | "collections::btree::set::BTreeSet"
                    | "collections::hash::map::HashMap"
                    | "collections::hash::set::HashSet"
                    | "collections::linked_list::LinkedList"
                    | "vec::Vec"
                    | "collections::vec_deque::VecDeque"
            )
        ) {
            return Ok(false);
        }
    }
    infinite_source(sema, source, bare(call.receiver().ok_or(Reason::NoNode)?)?)
}

fn infinite_source(
    sema: &Sema<'_>,
    source: &SourceFile,
    expression: ast::Expr,
) -> Result<bool, Reason> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only recognized unbounded sources or preserving adapters imply infinite iteration"
    )]
    match expression {
        ast::Expr::CallExpr(repeat) => {
            let range = repeat.syntax().text_range();
            let span = Span {
                start: u32::from(range.start()),
                end: u32::from(range.end()),
            };
            Ok(matches!(
                crate::vector::standard_repeat(sema, source, span)?,
                Answer::Holds(true)
            ))
        },
        ast::Expr::RangeExpr(range) => Ok(range.end().is_none()),
        ast::Expr::MethodCallExpr(call)
            if call.name_ref().is_some_and(|name| {
                matches!(
                    name.text(),
                    "cycle"
                        | "chain"
                        | "flat_map"
                        | "zip"
                        | "map"
                        | "filter"
                        | "filter_map"
                        | "by_ref"
                        | "skip"
                        | "inspect"
                        | "enumerate"
                        | "cloned"
                        | "rev"
                        | "peekable"
                        | "fuse"
                )
            }) && method_owner(sema, &call)? == Some(Container::Iterator) =>
        {
            match call.name_ref().ok_or(Reason::NoNode)?.text() {
                "cycle" => Ok(true),
                "chain" => {
                    let left = infinite_source(
                        sema,
                        source,
                        bare(call.receiver().ok_or(Reason::NoNode)?)?,
                    )?;
                    let right = infinite_source(sema, source, argument(&call)?)?;
                    Ok(left || right)
                },
                "zip" => {
                    let left = infinite_source(
                        sema,
                        source,
                        bare(call.receiver().ok_or(Reason::NoNode)?)?,
                    )?;
                    let right = infinite_source(sema, source, argument(&call)?)?;
                    Ok(left && right)
                },
                _ => infinite_source(sema, source, bare(call.receiver().ok_or(Reason::NoNode)?)?),
            }
        },
        ast::Expr::ParenExpr(paren) => {
            infinite_source(sema, source, paren.expr().ok_or(Reason::NoNode)?)
        },
        ast::Expr::BlockExpr(block) if block.statements().next().is_none() => {
            let Some(tail) = block.tail_expr() else {
                return Ok(false);
            };
            infinite_source(sema, source, tail)
        },
        _ => Ok(false),
    }
}

fn key_value_map(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(iter) = receiver_call(call)? else {
        return Ok(false);
    };
    let iter_name = iter.name_ref().ok_or(Reason::NoNode)?;
    if !matches!(iter_name.text(), "iter" | "into_iter") {
        return Ok(false);
    }
    let source = iter.receiver().ok_or(Reason::NoNode)?;
    let Some(collection) = collection_path(sema, &source)? else {
        return Ok(false);
    };
    if !matches!(
        collection.as_str(),
        "collections::hash::map::HashMap" | "collections::btree::map::BTreeMap"
    ) {
        return Ok(false);
    }
    let Some(iter_function) = sema.resolve_method_call(&iter) else {
        return Err(Reason::Unresolved);
    };
    if iter_name.text() == "into_iter" {
        if !definition::builtin_trait_method(
            sema.db,
            iter_function,
            "iter::traits::collect::IntoIterator",
        ) || !crate::written_msrv::supports(call.syntax(), (1, 54, 0))?
        {
            return Ok(false);
        }
    } else {
        let Some(Definition::Method {
            owner:
                Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
            name,
        }) = definition::method(sema, &iter)
        else {
            return Ok(false);
        };
        if name != "iter" || path != collection {
            return Ok(false);
        }
    }
    let ast::Expr::ClosureExpr(closure) = argument(call)? else {
        return Ok(false);
    };
    let mut params = closure.param_list().ok_or(Reason::NoNode)?.params();
    let Some(param) = params.next() else {
        return Ok(false);
    };
    let Some(ast::Pat::TuplePat(tuple)) = param.pat() else {
        return Ok(false);
    };
    if params.next().is_some() {
        return Ok(false);
    }
    let mut fields = tuple.syntax().children().filter_map(ast::Pat::cast);
    let Some(first) = fields.next() else {
        return Ok(false);
    };
    let Some(second) = fields.next() else {
        return Ok(false);
    };
    if fields.next().is_some() {
        return Ok(false);
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only wildcard spellings used by this projection are relevant"
    )]
    let is_wild = |pattern: &ast::Pat| match pattern {
        ast::Pat::WildcardPat(_) => true,
        ast::Pat::IdentPat(binding) => binding
            .name()
            .is_some_and(|name| name.text().starts_with('_')),
        _ => false,
    };
    let is_binding = |pattern: &ast::Pat| matches!(pattern, ast::Pat::IdentPat(binding) if binding.name().is_some());
    Ok(
        (is_wild(&first) && is_binding(&second) && !is_wild(&second))
            || (is_wild(&second) && is_binding(&first) && !is_wild(&first)),
    )
}

fn option_fold(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    initial: &ast::Expr,
    closure: &ast::ClosureExpr,
) -> Result<bool, Reason> {
    let ast::Expr::MethodCallExpr(adapter) = bare(call.receiver().ok_or(Reason::NoNode)?)? else {
        return Ok(false);
    };
    let Some(adapter_name) = adapter.name_ref().map(|name| name.text().to_string()) else {
        return Ok(false);
    };
    if !matches!(adapter_name.as_str(), "iter" | "iter_mut" | "into_iter") {
        return Ok(false);
    }
    let option = resolved_type(sema, &adapter.receiver().ok_or(Reason::NoNode)?)?;
    if !canonical_type(sema, &option, "option::Option") {
        return Ok(false);
    }
    let standard_adapter = if adapter_name == "into_iter" {
        sema.resolve_method_call(&adapter).is_some_and(|function| {
            definition::builtin_trait_method(
                sema.db,
                function,
                "iter::traits::collect::IntoIterator",
            )
        })
    } else {
        matches!(
            definition::method(sema, &adapter),
            Some(Definition::Method {
                owner: Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
                ..
            }) if path == "option::Option"
        )
    };
    if !standard_adapter {
        return Ok(false);
    }
    let reusable_initial = matches!(initial, ast::Expr::Literal(_))
        || (matches!(initial, ast::Expr::PathExpr(_))
            && local_of(sema, initial)?.is_some_and(|local| {
                !local.is_param(sema.db) && local.ty(sema.db).is_copy(sema.db)
            }));
    if !reusable_initial {
        return Ok(false);
    }
    let mut parameters = closure.param_list().ok_or(Reason::NoNode)?.params();
    let Some(accumulator) = parameters.next().and_then(|param| param.pat()) else {
        return Ok(false);
    };
    if parameters.next().is_none() || parameters.next().is_some() {
        return Ok(false);
    }
    let valid_accumulator = matches!(accumulator, ast::Pat::WildcardPat(_))
        || matches!(accumulator, ast::Pat::IdentPat(binding)
            if binding.pat().is_none() && binding.mut_token().is_none() && binding.ref_token().is_none());
    Ok(valid_accumulator)
}

fn fold_shape(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
    let Some(initial) = arguments.next() else {
        return Ok(false);
    };
    let Some(callback) = arguments.next() else {
        return Ok(false);
    };
    if arguments.next().is_some() {
        return Ok(false);
    }
    if let ast::Expr::ClosureExpr(closure) = &callback
        && option_fold(sema, call, &initial, closure)?
    {
        return Ok(true);
    }
    if !matches!(initial, ast::Expr::Literal(_)) {
        return Ok(false);
    }
    let initial_value = initial.syntax().text().to_string();
    let identity = match initial_value.as_str() {
        "false" => "||",
        "true" => "&&",
        _ => match crate::constant::direct(sema, &initial)? {
            whippy_evidence::Constant::Integer(0) => "+",
            whippy_evidence::Constant::Integer(1) => "*",
            whippy_evidence::Constant::Integer(_)
            | whippy_evidence::Constant::Runtime
            | whippy_evidence::Constant::Unknown => return Ok(false),
        },
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only a closure or resolved operator function can prove a supported fold"
    )]
    let closure = match callback {
        ast::Expr::ClosureExpr(closure) => closure,
        ast::Expr::PathExpr(path) => {
            let callback = ast::Expr::PathExpr(path);
            let Some(function) = function_of(sema, &callback)? else {
                return Ok(false);
            };
            let expected = match identity {
                "+" => ("add", ["ops::Add", "ops::arith::Add"]),
                "*" => ("mul", ["ops::Mul", "ops::arith::Mul"]),
                _ => return Ok(false),
            };
            return Ok(function.name(sema.db).as_str() == expected.0
                && expected
                    .1
                    .iter()
                    .any(|owner| definition::builtin_trait_method(sema.db, function, owner)));
        },
        _ => return Ok(false),
    };
    let mut params = closure.param_list().ok_or(Reason::NoNode)?.params();
    let Some(first) = params.next().and_then(|param| param.pat()) else {
        return Ok(false);
    };
    let Some(second) = params.next().and_then(|param| param.pat()) else {
        return Ok(false);
    };
    if params.next().is_some() {
        return Ok(false);
    }
    let body = simple_tail(closure.body().ok_or(Reason::NoNode)?, true)?;
    let ast::Expr::BinExpr(binary) = body else {
        return Ok(false);
    };
    let Some(left) = binary.lhs() else {
        return Ok(false);
    };
    let Some(right) = binary.rhs() else {
        return Ok(false);
    };
    let Some(accumulator) = fold_local(sema, &first)? else {
        return Ok(false);
    };
    let Some(item) = fold_local(sema, &second)? else {
        return Ok(false);
    };
    let Some(operator) = binary.op_token().map(|token| token.text().to_string()) else {
        return Ok(false);
    };
    if operator != identity {
        return Ok(false);
    }
    let left_local = local_of(sema, &left)?;
    let right_local = local_of(sema, &right)?;
    let accumulator_left = left_local == Some(accumulator);
    let accumulator_right = right_local == Some(accumulator);
    if operator == "||" || operator == "&&" {
        Ok(accumulator_left || accumulator_right)
    } else {
        Ok((accumulator_left && right_local == Some(item))
            || (accumulator_right && left_local == Some(item)))
    }
}

fn fold_local<'db>(sema: &Sema<'db>, pattern: &ast::Pat) -> Result<Option<Local<'db>>, Reason> {
    if matches!(pattern, ast::Pat::IdentPat(binding) if binding.ref_token().is_some()) {
        return Ok(None);
    }
    local_for_pattern(sema, pattern)
}

fn eager_clone(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(cloned) = receiver_call(call)? else {
        return Ok(false);
    };
    if cloned.name_ref().is_none_or(|name| name.text() != "cloned")
        || method_owner(sema, &cloned)? != Some(Container::Iterator)
    {
        return Ok(false);
    }
    let source = cloned.receiver().ok_or(Reason::NoNode)?;
    let item = resolved_type(sema, &source)?
        .iterator_item(sema.db)
        .ok_or(Reason::UnknownType)?;
    let Some(inner) = item.as_reference_inner() else {
        return Ok(false);
    };
    if inner.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if inner.is_copy(sema.db) {
        return Ok(false);
    }
    // Flattening before cloning needs IntoIterator on the borrowed item.
    Ok(call.name_ref().ok_or(Reason::NoNode)?.text() != "flatten"
        || item.into_iterator_iter(sema.db).is_some())
}

fn local_for_pattern<'db>(
    sema: &Sema<'db>,
    pattern: &ast::Pat,
) -> Result<Option<Local<'db>>, Reason> {
    let ast::Pat::IdentPat(binding) = pattern else {
        return Ok(None);
    };
    if binding.pat().is_some() || binding.mut_token().is_some() {
        return Ok(None);
    }
    Ok(Some(sema.to_def(binding).ok_or(Reason::Unresolved)?))
}

fn borrowed_into_iter(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let method = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    if !definition::builtin_trait_method(sema.db, method, "iter::traits::collect::IntoIterator") {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    if matches!(bare(receiver)?, ast::Expr::CallExpr(_))
        && !implicit_borrowed_collection(sema, &info.original)
    {
        return Ok(false);
    }
    let ty = info.adjusted();
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !ty.is_reference() {
        return Ok(false);
    }
    let collection = ty.strip_references();
    if collection.is_array() || collection.as_slice().is_some() {
        return Ok(true);
    }
    let path = collection
        .as_adt()
        .and_then(|adt| definition::builtin_path(sema.db, ModuleDef::Adt(adt)));
    if matches!(path.as_deref(), Some("rc::Rc" | "sync::Arc")) {
        return Ok(collection
            .type_arguments()
            .next()
            .is_some_and(|argument| argument.is_slice()));
    }
    Ok(matches!(
        path.as_deref(),
        Some(
            "option::Option"
                | "result::Result"
                | "vec::Vec"
                | "path::Path"
                | "path::PathBuf"
                | "collections::btree::map::BTreeMap"
                | "collections::btree::set::BTreeSet"
                | "collections::hash::map::HashMap"
                | "collections::hash::set::HashSet"
                | "collections::linked_list::LinkedList"
                | "collections::binary_heap::BinaryHeap"
                | "collections::vec_deque::VecDeque"
        )
    ))
}

fn implicit_borrowed_collection(sema: &Sema<'_>, original: &ra_ap_hir::Type<'_>) -> bool {
    let original = original.strip_references();
    let Some(adt) = original.as_adt() else {
        return false;
    };
    match definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() {
        Some("path::Path" | "path::PathBuf") => true,
        Some("rc::Rc" | "sync::Arc") => original.type_arguments().next().is_some_and(|argument| {
            argument.is_slice()
                || argument
                    .as_reference()
                    .is_some_and(|(pointee, _)| pointee.is_slice())
        }),
        _ => false,
    }
}

fn search_is_some(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Option) {
        return Ok(false);
    }
    let Some(find) = receiver_call(call)? else {
        return Ok(false);
    };
    Ok(find
        .name_ref()
        .is_some_and(|name| matches!(name.text(), "find" | "position" | "rposition"))
        && method_owner(sema, &find)? == Some(Container::Iterator))
}

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    kind: IteratorMap,
) -> Result<Answer, Reason> {
    if kind == IteratorMap::ManualFlatten {
        return Ok(Answer::Holds(crate::adapter_flow::manual_flatten(
            sema, source, span,
        )?));
    }
    if kind == IteratorMap::UnusedEnumerateIndex {
        return crate::enumerate_discard::of(sema, source, span);
    }
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if matches!(
        kind,
        IteratorMap::ShadowedArrayIntoIter | IteratorMap::ShadowedBoxedSliceIntoIter
    ) {
        return Ok(Answer::Holds(shadowed_into_iter(sema, &call, kind)?));
    }
    let owner = match method_owner(sema, &call) {
        Err(Reason::Unresolved) if kind == IteratorMap::OutOfBounds => {
            return crate::iter_out_of_bounds::recovered_vector(sema, &call);
        },
        result => result?,
    };
    match kind {
        IteratorMap::MapFlatten => {
            let Some(map) = mapped_receiver(&call)? else {
                return Ok(Answer::Holds(false));
            };
            if owner.is_none() || owner != method_owner(sema, &map)? {
                return Ok(Answer::Holds(false));
            }
            let container_path = match owner {
                Some(Container::Option) => "option::Option",
                Some(Container::Result) => "result::Result",
                Some(Container::Iterator) => return Ok(Answer::Holds(true)),
                None => return Ok(Answer::Holds(false)),
            };
            let receiver = map.receiver().ok_or(Reason::NoNode)?;
            Ok(Answer::Holds(canonical_type(
                sema,
                &resolved_type(sema, &receiver)?,
                container_path,
            )))
        },
        IteratorMap::MapClone => {
            crate::map_cloning::of(sema, &call, owner, crate::map_cloning::AsRefMap::Ordinary)
        },
        IteratorMap::MapIdentity => Ok(Answer::Holds(
            matches!(
                owner,
                Some(Container::Iterator | Container::Option | Container::Result)
            ) && identity(
                sema,
                &argument(&call)?,
                false,
                owner == Some(Container::Iterator),
            )?,
        )),
        IteratorMap::BorrowedIntoIter => Ok(Answer::Holds(borrowed_into_iter(sema, &call)?)),
        IteratorMap::PredicateMap => Ok(Answer::Holds(crate::predicate_map::applies(
            sema, &call, owner,
        )?)),
        IteratorMap::SearchIsSome => Ok(Answer::Holds(search_is_some(sema, &call, owner)?)),
        IteratorMap::StringSearch => {
            if owner != Some(Container::Option) {
                return Ok(Answer::Holds(false));
            }
            let Some(search) = receiver_call(&call)? else {
                return Ok(Answer::Holds(false));
            };
            Ok(Answer::Holds(
                crate::string_facts::find_with_string_pattern(sema, &search)?,
            ))
        },
        IteratorMap::LinesFilterMapOk => Ok(Answer::Holds(
            crate::adapter_flow::lines_filter_map_ok(sema, &call, owner)?,
        )),
        IteratorMap::SuspiciousMap => Ok(Answer::Holds(crate::adapter_flow::suspicious_map(
            sema, &call, owner,
        )?)),
        IteratorMap::ManualTryFold => Ok(Answer::Holds(crate::adapter_flow::manual_try_fold(
            sema, &call, owner,
        )?)),
        IteratorMap::ResultFilterMap => Ok(Answer::Holds(crate::adapter_flow::result_filter_map(
            sema, &call, owner,
        )?)),
        IteratorMap::InspectForEach => Ok(Answer::Holds(crate::adapter_flow::inspect_for_each(
            sema, &call, owner,
        )?)),
        IteratorMap::NeedlessForEach => Ok(Answer::Holds(crate::adapter_flow::needless_for_each(
            sema, &call, owner,
        )?)),
        IteratorMap::ManualInspect => Ok(Answer::Holds(crate::adapter_flow::manual_inspect(
            sema, &call, owner,
        )?)),
        _ if owner != Some(Container::Iterator) => Ok(Answer::Holds(false)),
        IteratorMap::FilterMapIdentity => Ok(Answer::Holds(
            !directly_empty_array(&call)? && identity(sema, &argument(&call)?, true, false)?,
        )),
        IteratorMap::FlatMapIdentity => Ok(Answer::Holds(identity(
            sema,
            &argument(&call)?,
            false,
            false,
        )?)),
        IteratorMap::MapAllAnyIdentity => {
            let Some(map) = mapped_receiver(&call)? else {
                return Ok(Answer::Holds(false));
            };
            Ok(Answer::Holds(
                method_owner(sema, &map)? == Some(Container::Iterator)
                    && identity(sema, &argument(&call)?, true, false)?,
            ))
        },
        IteratorMap::UnnecessaryOptionMap => Ok(Answer::Holds(crate::option_mapping::of(
            sema,
            argument(&call)?,
        )?)),
        IteratorMap::FilterMapBoolThen => Ok(Answer::Holds(boolean_then(sema, argument(&call)?)?)),
        IteratorMap::UnusedEnumerateIndex
        | IteratorMap::ManualFlatten
        | IteratorMap::ShadowedArrayIntoIter
        | IteratorMap::ShadowedBoxedSliceIntoIter => Err(Reason::NoNode),
        IteratorMap::CollectionCount => Ok(Answer::Holds(collection_count(sema, &call, owner)?)),
        IteratorMap::InfiniteConsumer => Ok(Answer::Holds(infinite_consumer(
            sema, source, &call, owner,
        )?)),
        IteratorMap::KeyValueMap => Ok(Answer::Holds(key_value_map(sema, &call, owner)?)),
        IteratorMap::UnnecessaryFold => Ok(Answer::Holds(
            owner == Some(Container::Iterator) && fold_shape(sema, &call)?,
        )),
        IteratorMap::EagerClone => Ok(Answer::Holds(eager_clone(sema, &call, owner)?)),
        IteratorMap::OutOfBounds => crate::iter_out_of_bounds::check(sema, &call, owner),
    }
}

fn shadowed_into_iter(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    kind: IteratorMap,
) -> Result<bool, Reason> {
    use ra_ap_hir::{Adjust, AutoBorrow};

    let Some(function) = sema.resolve_method_call(call) else {
        return Ok(false);
    };
    if !crate::definition::builtin_trait_method(
        sema.db,
        function,
        "iter::traits::collect::IntoIterator",
    ) {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    let Some(adjusted) = info.adjusted else {
        return Ok(false);
    };
    let Some(adjustments) = sema.expr_adjustments(&receiver) else {
        return Err(Reason::UnknownType);
    };
    if !matches!(adjustments.as_slice(), [step] if matches!(step.kind, Adjust::Borrow(AutoBorrow::Ref(_))))
    {
        return Ok(false);
    }
    match kind {
        IteratorMap::ShadowedArrayIntoIter => Ok(info.original.is_array()
            && adjusted
                .as_reference()
                .is_some_and(|(inner, _)| inner.is_array())),
        IteratorMap::ShadowedBoxedSliceIntoIter => Ok(boxed_slice(sema, &info.original)
            && adjusted
                .as_reference()
                .is_some_and(|(inner, _)| boxed_slice(sema, &inner))),
        _ => Ok(false),
    }
}

fn boxed_slice(sema: &Sema<'_>, ty: &ra_ap_hir::Type<'_>) -> bool {
    crate::implicit_clone::builtin_type(sema, ty).as_deref() == Some("boxed::Box")
        && ty
            .type_arguments()
            .next()
            .is_some_and(|pointee| pointee.is_slice())
}
