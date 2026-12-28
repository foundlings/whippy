//! Resolution for direct iterator transformations and standard map containers.
use crate::{answer::node, definition};
use ra_ap_hir::{Function, Local, ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasArgList, HasGenericArgs, RangeItem},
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

fn reconstructs(sema: &Sema<'_>, pattern: ast::Pat, value: ast::Expr) -> Result<bool, Reason> {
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
        if !reconstructs(sema, pattern, value)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn identity(sema: &Sema<'_>, expr: &ast::Expr, allow_annotations: bool) -> Result<bool, Reason> {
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
        return reconstructs(sema, param.pat().ok_or(Reason::NoNode)?, body);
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

fn mapped_receiver(call: &ast::MethodCallExpr) -> Result<Option<ast::MethodCallExpr>, Reason> {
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
    Ok(method.name(sema.db).as_str() == "then"
        && method.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && sema
            .type_of_expr(&then.receiver().ok_or(Reason::NoNode)?)
            .ok_or(Reason::UnknownType)?
            .adjusted()
            .strip_references()
            .is_bool()
        && matches!(argument(&then)?, ast::Expr::ClosureExpr(_)))
}

fn receiver_call(call: &ast::MethodCallExpr) -> Result<Option<ast::MethodCallExpr>, Reason> {
    Ok(match bare(call.receiver().ok_or(Reason::NoNode)?)? {
        ast::Expr::MethodCallExpr(inner) => Some(inner),
        _ => None,
    })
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
        iter.name_ref().as_ref().map(|name| name.text()),
        Some("iter" | "iter_mut" | "into_iter" | "values" | "values_mut" | "keys")
    ) {
        return Ok(false);
    }
    let source = iter.receiver().ok_or(Reason::NoNode)?;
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
    if owner != Some(Container::Iterator)
        || call.name_ref().is_none_or(|name| name.text() != "count")
    {
        return Ok(false);
    }
    infinite_source(sema, source, bare(call.receiver().ok_or(Reason::NoNode)?)?)
}

fn infinite_source(
    sema: &Sema<'_>,
    source: &SourceFile,
    expression: ast::Expr,
) -> Result<bool, Reason> {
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
                    "map"
                        | "filter"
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
            infinite_source(sema, source, bare(call.receiver().ok_or(Reason::NoNode)?)?)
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
    if !matches!(
        iter.name_ref().as_ref().map(|name| name.text()),
        Some("iter" | "into_iter")
    ) {
        return Ok(false);
    }
    let source = iter.receiver().ok_or(Reason::NoNode)?;
    if !matches!(
        collection_path(sema, &source)?.as_deref(),
        Some("collections::hash::map::HashMap" | "collections::btree::map::BTreeMap")
    ) {
        return Ok(false);
    }
    let ast::Expr::ClosureExpr(closure) = argument(call)? else {
        return Ok(false);
    };
    let mut params = closure.param_list().ok_or(Reason::NoNode)?.params();
    let Some(param) = params.next() else {
        return Ok(false);
    };
    Ok(params.next().is_none() && matches!(param.pat(), Some(ast::Pat::TuplePat(_))))
}

fn fold_shape(call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let ast::Expr::ClosureExpr(closure) = argument(call)? else {
        return Ok(false);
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
    let ast::Expr::BinExpr(binary) = closure.body().ok_or(Reason::NoNode)? else {
        return Ok(false);
    };
    let Some(left) = binary.lhs() else {
        return Ok(false);
    };
    let Some(right) = binary.rhs() else {
        return Ok(false);
    };
    Ok(
        left.syntax().text().to_string() == first.syntax().text().to_string()
            && right.syntax().text().to_string() == second.syntax().text().to_string()
            && binary
                .op_token()
                .is_some_and(|token| matches!(token.text(), "+" | "*" | "&&" | "||")),
    )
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
    let Some(iter) = receiver_call(&cloned)? else {
        return Ok(false);
    };
    if !iter
        .name_ref()
        .is_some_and(|name| matches!(name.text(), "iter" | "values"))
    {
        return Ok(false);
    }
    let source = iter.receiver().ok_or(Reason::NoNode)?;
    let ty = resolved_type(sema, &source)?;
    let Some(adt) = ty.as_adt() else {
        return Ok(false);
    };
    if !matches!(
        definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref(),
        Some("vec::Vec" | "collections::hash::map::HashMap" | "collections::btree::map::BTreeMap")
    ) {
        return Ok(false);
    }
    Ok(ty
        .type_arguments()
        .any(|item| canonical_type(sema, &item, "string::String")))
}

fn manual_find_map(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(find) = receiver_call(call)? else {
        return Ok(false);
    };
    if !find.name_ref().is_some_and(|name| name.text() == "find")
        || method_owner(sema, &find)? != Some(Container::Iterator)
    {
        return Ok(false);
    }
    let ast::Expr::ClosureExpr(predicate) = argument(&find)? else {
        return Ok(false);
    };
    let ast::Expr::MethodCallExpr(check) =
        simple_tail(predicate.body().ok_or(Reason::NoNode)?, false)?
    else {
        return Ok(false);
    };
    let ast::Expr::ClosureExpr(extraction) = argument(call)? else {
        return Ok(false);
    };
    let ast::Expr::MethodCallExpr(extract) =
        simple_tail(extraction.body().ok_or(Reason::NoNode)?, false)?
    else {
        return Ok(false);
    };
    Ok(check
        .name_ref()
        .is_some_and(|name| matches!(name.text(), "is_some" | "is_ok"))
        && extract
            .name_ref()
            .is_some_and(|name| matches!(name.text(), "unwrap" | "ok")))
}

fn out_of_bounds_skip(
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
    if iter.name_ref().is_none_or(|name| name.text() != "iter") {
        return Ok(false);
    }
    let source = iter.receiver().ok_or(Reason::NoNode)?;
    let ast::Expr::ArrayExpr(array) = bare(source)? else {
        return Ok(false);
    };
    let length = array.exprs().count();
    Ok(
        matches!(crate::constant::direct(sema, &argument(call)?)?, whippy_evidence::Constant::Integer(value)
        if value > i128::try_from(length).map_err(|_| Reason::UnknownType)?),
    )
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
    Ok(find.name_ref().is_some_and(|name| name.text() == "find")
        && method_owner(sema, &find)? == Some(Container::Iterator))
}

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    kind: IteratorMap,
) -> Result<Answer, Reason> {
    if kind == IteratorMap::UnusedEnumerateIndex {
        return crate::enumerate_discard::of(sema, source, span);
    }
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let owner = method_owner(sema, &call)?;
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
        IteratorMap::MapClone => crate::map_cloning::of(sema, &call, owner),
        IteratorMap::MapIdentity => Ok(Answer::Holds(
            matches!(
                owner,
                Some(Container::Iterator | Container::Option | Container::Result)
            ) && identity(sema, &argument(&call)?, true)?,
        )),
        _ if owner != Some(Container::Iterator) => Ok(Answer::Holds(false)),
        IteratorMap::FilterMapIdentity => Ok(Answer::Holds(
            !directly_empty_array(&call)? && identity(sema, &argument(&call)?, true)?,
        )),
        IteratorMap::FlatMapIdentity => {
            Ok(Answer::Holds(identity(sema, &argument(&call)?, false)?))
        },
        IteratorMap::MapAllAnyIdentity => {
            let Some(map) = mapped_receiver(&call)? else {
                return Ok(Answer::Holds(false));
            };
            Ok(Answer::Holds(
                method_owner(sema, &map)? == Some(Container::Iterator)
                    && identity(sema, &argument(&call)?, true)?,
            ))
        },
        IteratorMap::UnnecessaryOptionMap => Ok(Answer::Holds(crate::option_mapping::of(
            sema,
            argument(&call)?,
        )?)),
        IteratorMap::FilterMapBoolThen => Ok(Answer::Holds(boolean_then(sema, argument(&call)?)?)),
        IteratorMap::UnusedEnumerateIndex => Err(Reason::NoNode),
        IteratorMap::CollectionCount => Ok(Answer::Holds(collection_count(sema, &call, owner)?)),
        IteratorMap::InfiniteConsumer => Ok(Answer::Holds(infinite_consumer(
            sema, source, &call, owner,
        )?)),
        IteratorMap::KeyValueMap => Ok(Answer::Holds(key_value_map(sema, &call, owner)?)),
        IteratorMap::UnnecessaryFold => Ok(Answer::Holds(
            owner == Some(Container::Iterator) && fold_shape(&call)?,
        )),
        IteratorMap::EagerClone => Ok(Answer::Holds(eager_clone(sema, &call, owner)?)),
        IteratorMap::ManualFindMap => Ok(Answer::Holds(manual_find_map(sema, &call, owner)?)),
        IteratorMap::OutOfBoundsSkip => Ok(Answer::Holds(out_of_bounds_skip(sema, &call, owner)?)),
        IteratorMap::SearchIsSome => Ok(Answer::Holds(search_is_some(sema, &call, owner)?)),
    }
}
