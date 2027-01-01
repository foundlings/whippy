//! Typed checks for iterator flows that discard, filter or observe items.
use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_hir::{Adjust, AutoBorrow, Mutability};
use crate::{
    answer::node,
    definition,
    iterator_maps::{
        self, Container, Sema, argument, canonical_type, function_of, local_of, method_owner,
        one_parameter, resolved_type, simple_tail,
    },
};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::ast::HasLoopBody as _;
use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, TextRange, ast};
use whippy_evidence::{Reason, Span};

pub(crate) fn lines_filter_map_ok(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    if !crate::written_msrv::supports(call.syntax(), (1, 57, 0))? {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let lines = resolved_type(sema, &receiver)?;
    if !canonical_type(sema, &lines, "io::util::Lines")
        && !canonical_type(sema, &lines, "io::Lines")
    {
        return Ok(false);
    }
    match call
        .name_ref()
        .map(|name| name.text().to_string())
        .as_deref()
    {
        Some("flatten") => Ok(true),
        Some("filter_map" | "flat_map") => {
            let callback = argument(call)?;
            if let Some(function) = function_of(sema, &callback)? {
                return Ok(function.name(sema.db).as_str() == "ok"
                    && function.module(sema.db).krate(sema.db).is_builtin(sema.db));
            }
            let ast::Expr::ClosureExpr(closure) = callback else {
                return Ok(false);
            };
            let param = one_parameter(&closure)?;
            let Some(binding) = param.pat().and_then(|pattern| match pattern {
                ast::Pat::IdentPat(binding) => Some(binding),
                ast::Pat::BoxPat(_)
                | ast::Pat::CfgPredPat(_)
                | ast::Pat::ConstBlockPat(_)
                | ast::Pat::DerefPat(_)
                | ast::Pat::LiteralPat(_)
                | ast::Pat::MacroPat(_)
                | ast::Pat::NotNull(_)
                | ast::Pat::OrPat(_)
                | ast::Pat::ParenPat(_)
                | ast::Pat::PathPat(_)
                | ast::Pat::RangePat(_)
                | ast::Pat::RecordPat(_)
                | ast::Pat::RefPat(_)
                | ast::Pat::RestPat(_)
                | ast::Pat::SlicePat(_)
                | ast::Pat::TuplePat(_)
                | ast::Pat::TupleStructPat(_)
                | ast::Pat::WildcardPat(_) => None,
            }) else {
                return Ok(false);
            };
            let body = simple_tail(closure.body().ok_or(Reason::NoNode)?, false)?;
            let ast::Expr::MethodCallExpr(ok) = body else {
                return Ok(false);
            };
            let receiver = ok.receiver().ok_or(Reason::NoNode)?;
            let Some(local) = local_of(sema, &receiver)? else {
                return Ok(false);
            };
            Ok(ok.name_ref().is_some_and(|name| name.text() == "ok")
                && sema.to_def(&binding) == Some(local)
                && method_owner(sema, &ok)? == Some(Container::Result))
        },
        _ => Ok(false),
    }
}

pub(crate) fn suspicious_map(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(map) = iterator_maps::mapped_receiver(call)? else {
        return Ok(false);
    };
    if method_owner(sema, &map)? != Some(Container::Iterator) {
        return Ok(false);
    }
    let callback = argument(&map)?;
    let closure = match callback {
        ast::Expr::ClosureExpr(closure) => closure,
        ast::Expr::PathExpr(_) => {
            let Some(local) = local_of(sema, &callback)? else {
                return Ok(false);
            };
            if local.is_mut(sema.db) {
                return Ok(false);
            }
            let source = callback
                .syntax()
                .ancestors()
                .find_map(SourceFile::cast)
                .ok_or(Reason::NoNode)?;
            let declaration = source.syntax().descendants().find_map(|node| {
                let statement = ast::LetStmt::cast(node)?;
                let pattern = statement.pat()?;
                let binding = iterator_maps::ordinary_binding(pattern)?;
                (sema.to_def(&binding) == Some(local)).then_some(statement)
            });
            let Some(declaration) = declaration else {
                return Ok(false);
            };
            let Some(ast::Expr::ClosureExpr(closure)) = declaration.initializer() else {
                return Ok(false);
            };
            closure
        },
        _ => return Ok(false),
    };
    let body = closure.body().ok_or(Reason::NoNode)?;
    let output = sema.type_of_expr(&body).ok_or(Reason::UnknownType)?;
    let has_macro = body
        .syntax()
        .descendants()
        .any(|node| ast::MacroCall::can_cast(node.kind()));
    let mutated = crate::fallback_borrow::mutated(sema, &body)?;
    Ok(!output.original.is_unit() && !has_macro && mutated.is_empty())
}

pub(crate) fn manual_try_fold(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
    let Some(initial) = arguments.next() else {
        return Ok(false);
    };
    let Some(callback) = arguments.next() else {
        return Ok(false);
    };
    if arguments.next().is_some() || !matches!(callback, ast::Expr::ClosureExpr(_)) {
        return Ok(false);
    }
    if !crate::written_msrv::supports(call.syntax(), (1, 27, 0))? {
        return Ok(false);
    }
    let initial_type = resolved_type(sema, &initial)?;
    let Some(adt) = initial_type.as_adt() else {
        return Ok(false);
    };
    let Some(path) = definition::builtin_path(sema.db, ModuleDef::Adt(adt)) else {
        return Ok(false);
    };
    Ok(matches!(
        path.as_str(),
        "result::Result" | "option::Option" | "ops::control_flow::ControlFlow"
    ))
}

pub(crate) fn result_filter_map(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(filter) = iterator_maps::receiver_call(call)? else {
        return Ok(false);
    };
    if filter.name_ref().is_none_or(|name| name.text() != "filter")
        || method_owner(sema, &filter)? != Some(Container::Iterator)
    {
        return Ok(false);
    }
    let predicate = argument(&filter)?;
    let extraction = argument(call)?;
    Ok(
        result_callback(sema, &predicate, "is_ok")?
            && result_callback(sema, &extraction, "unwrap")?,
    )
}

fn result_callback(sema: &Sema<'_>, callback: &ast::Expr, name: &str) -> Result<bool, Reason> {
    if let ast::Expr::PathExpr(_) = callback {
        let Some(function) = function_of(sema, callback)? else {
            return Ok(false);
        };
        let written = callback.syntax().text().to_string();
        return Ok(function.name(sema.db).as_str() == name
            && function.module(sema.db).krate(sema.db).is_builtin(sema.db)
            && written.contains("Result::"));
    }
    let ast::Expr::ClosureExpr(closure) = callback else {
        return Ok(false);
    };
    let body = simple_tail(closure.body().ok_or(Reason::NoNode)?, false)?;
    let ast::Expr::MethodCallExpr(method) = body else {
        return Ok(false);
    };
    if method
        .name_ref()
        .is_none_or(|method_name| method_name.text() != name)
        || method_owner(sema, &method)? != Some(Container::Result)
    {
        return Ok(false);
    }
    let Some(receiver) = method.receiver() else {
        return Ok(false);
    };
    let parameter = one_parameter(closure)?;
    let Some(ast::Pat::IdentPat(binding)) = parameter.pat() else {
        return Ok(false);
    };
    Ok(local_of(sema, &receiver)? == sema.to_def(&binding))
}

pub(crate) fn inspect_for_each(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(inspect) = iterator_maps::receiver_call(call)? else {
        return Ok(false);
    };
    Ok(inspect
        .name_ref()
        .is_some_and(|name| name.text() == "inspect")
        && method_owner(sema, &inspect)? == Some(Container::Iterator))
}

pub(crate) fn needless_for_each(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    use crate::definition;
    use ra_ap_hir::ModuleDef;

    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ast::Expr::MethodCallExpr(iterator) = crate::iterator_maps::bare(receiver)? else {
        return Ok(false);
    };
    let method = iterator
        .name_ref()
        .ok_or(Reason::NoNode)?
        .text()
        .to_string();
    if !matches!(
        method.as_str(),
        "iter" | "iter_mut" | "into_iter" | "keys" | "values"
    ) || iterator
        .arg_list()
        .ok_or(Reason::NoNode)?
        .args()
        .next()
        .is_some()
        || !matches!(
            iterator
                .receiver()
                .and_then(|expression| crate::iterator_maps::bare(expression).ok()),
            Some(ast::Expr::ArrayExpr(_) | ast::Expr::CallExpr(_) | ast::Expr::PathExpr(_))
        )
    {
        return Ok(false);
    }
    let Some(function) = sema.resolve_method_call(&iterator) else {
        return Ok(false);
    };
    if !function.module(sema.db).krate(sema.db).is_builtin(sema.db) {
        return Ok(false);
    }
    let source = iterator.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&source)
        .ok_or(Reason::UnknownType)?
        .original;
    let collection = ty.strip_references();
    let standard = standard_iteration_collection(sema, &collection);
    if !standard {
        return Ok(false);
    }
    if matches!(method.as_str(), "keys" | "values")
        && !collection.as_adt().is_some_and(|adt| {
            definition::builtin_path(sema.db, ModuleDef::Adt(adt)).is_some_and(|path| {
                matches!(
                    path.as_str(),
                    "collections::btree::map::BTreeMap" | "collections::hash::map::HashMap"
                )
            })
        })
    {
        return Ok(false);
    }
    Ok(true)
}

fn standard_iteration_collection(sema: &Sema<'_>, ty: &ra_ap_hir::Type<'_>) -> bool {
    use ra_ap_hir::ModuleDef;
    ty.is_array()
        || ty.as_slice().is_some()
        || ty.as_adt().is_some_and(|adt| {
            crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).is_some_and(|path| {
                matches!(
                    path.as_str(),
                    "vec::Vec"
                        | "collections::vec_deque::VecDeque"
                        | "collections::linked_list::LinkedList"
                        | "collections::binary_heap::BinaryHeap"
                        | "collections::btree::map::BTreeMap"
                        | "collections::btree::set::BTreeSet"
                        | "collections::hash::map::HashMap"
                        | "collections::hash::set::HashSet"
                )
            })
        })
}

pub(crate) fn manual_inspect(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if !matches!(
        owner,
        Some(Container::Iterator | Container::Option | Container::Result)
    ) {
        return Ok(false);
    }
    if matches!(owner, Some(Container::Option | Container::Result))
        && !crate::written_msrv::supports(call.syntax(), (1, 76, 0))?
    {
        return Ok(false);
    }
    let callback = argument(call)?;
    let ast::Expr::ClosureExpr(closure) = callback else {
        return Ok(false);
    };
    let params = closure.param_list().ok_or(Reason::NoNode)?.params();
    let Some(param) = params.into_iter().next().and_then(|param| param.pat()) else {
        return Ok(false);
    };
    let ast::Pat::IdentPat(binding) = param else {
        return Ok(false);
    };
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let parameter_type = local.ty(sema.db);
    if parameter_type.is_reference() {
        return Ok(false);
    }
    let body = closure.body().ok_or(Reason::NoNode)?;
    let ast::Expr::BlockExpr(block) = body else {
        return Ok(false);
    };
    if block.statements().next().is_none() {
        return Ok(false);
    }
    let Some(tail) = block.tail_expr() else {
        return Ok(false);
    };
    let Some(return_bindings) = direct_return_bindings(sema, &block, &closure, local)? else {
        return Ok(false);
    };
    if has_unknown_macro(sema, &block)? {
        return Ok(false);
    }
    let Some(returned_type) = sema.type_of_expr(&tail) else {
        return Err(Reason::UnknownType);
    };
    if local_of(sema, &tail)? != Some(local) || returned_type.original != parameter_type {
        return Ok(false);
    }
    if parameter_type.is_copy(sema.db) {
        return Ok(true);
    }
    // Implicit format captures are absent from the written path traversal.
    let name = tail.syntax().text().to_string();
    if block
        .syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .filter_map(|call| call.token_tree())
        .any(|tokens| {
            let text = tokens.syntax().text().to_string();
            text.split('{')
                .skip(1)
                .any(|field| field.split([':', '}']).next() == Some(name.as_str()))
        })
    {
        return Ok(false);
    }
    noncopy_observations_are_safe(sema, &block, local, &tail, &return_bindings)
}

fn direct_return_bindings(
    sema: &Sema<'_>,
    block: &ast::BlockExpr,
    closure: &ast::ClosureExpr,
    local: ra_ap_hir::Local<'_>,
) -> Result<Option<Vec<TextRange>>, Reason> {
    let mut ranges = Vec::new();
    for returned in block
        .syntax()
        .descendants()
        .filter_map(ast::ReturnExpr::cast)
    {
        let mut nested_closure = false;
        for ancestor in returned.syntax().ancestors() {
            if ancestor == *closure.syntax() {
                if !nested_closure {
                    let Some(value) = returned.expr() else {
                        return Ok(None);
                    };
                    let value = iterator_maps::bare(value)?;
                    if !matches!(&value, ast::Expr::PathExpr(_))
                        || local_of(sema, &value)? != Some(local)
                    {
                        return Ok(None);
                    }
                    ranges.push(value.syntax().text_range());
                }
                break;
            }
            if ast::ClosureExpr::can_cast(ancestor.kind()) {
                nested_closure = true;
            }
        }
    }
    Ok(Some(ranges))
}

fn has_unknown_macro(sema: &Sema<'_>, block: &ast::BlockExpr) -> Result<bool, Reason> {
    for call in block
        .syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
    {
        let Some(name) = call
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
        else {
            return Ok(true);
        };
        let formatting = matches!(
            name.text(),
            "print" | "println" | "eprint" | "eprintln" | "write" | "writeln"
        ) && crate::macro_operand::builtin_macro(sema, &call).is_some();
        if !formatting && !empty_builtin_panic(sema, &call)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn empty_builtin_panic(sema: &Sema<'_>, call: &ast::MacroCall) -> Result<bool, Reason> {
    let Some(item) = crate::macro_scope::written_macro(sema, call) else {
        return Ok(false);
    };
    if !item.module(sema.db).krate(sema.db).is_builtin(sema.db)
        || item.is_proc_macro()
        || item.name(sema.db).as_str() != "panic"
    {
        return Ok(false);
    }
    let tree = call.token_tree().ok_or(Reason::NoNode)?;
    let has_argument = tree
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .any(|token| !matches!(token.text(), "(" | ")" | "{" | "}"));
    Ok(!has_argument)
}

fn noncopy_observations_are_safe(
    sema: &Sema<'_>,
    block: &ast::BlockExpr,
    local: ra_ap_hir::Local<'_>,
    tail: &ast::Expr,
    return_bindings: &[TextRange],
) -> Result<bool, Reason> {
    for path in block.syntax().descendants().filter_map(ast::PathExpr::cast) {
        if local_of(sema, &ast::Expr::PathExpr(path.clone()))? != Some(local) {
            continue;
        }
        let path_range = path.syntax().text_range();
        if path_range == tail.syntax().text_range() || return_bindings.contains(&path_range) {
            continue;
        }
        if path
            .syntax()
            .parent()
            .and_then(ast::RefExpr::cast)
            .is_some_and(|reference| {
                reference.raw_token().is_none() && reference.mut_token().is_none()
            })
        {
            continue;
        }
        let path_expr = ast::Expr::PathExpr(path.clone());
        if shared_method_receiver(sema, &path_expr) {
            continue;
        }
        let Some(field) = path.syntax().parent().and_then(ast::FieldExpr::cast) else {
            return Ok(false);
        };
        let field_type = resolved_type(sema, &ast::Expr::FieldExpr(field.clone()))?;
        if field_type.is_copy(sema.db) {
            continue;
        }
        let field_expr = ast::Expr::FieldExpr(field.clone());
        let Some(call) = field.syntax().parent().and_then(ast::MethodCallExpr::cast) else {
            return Ok(false);
        };
        let Some(receiver) = call.receiver() else {
            return Ok(false);
        };
        if receiver.syntax().text_range() != field.syntax().text_range()
            || !sema
                .expr_adjustments(&field_expr)
                .is_some_and(|adjustments| {
                    adjustments.iter().any(|adjustment| {
                        matches!(
                            adjustment.kind,
                            Adjust::Borrow(AutoBorrow::Ref(Mutability::Shared))
                        )
                    })
                })
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn shared_method_receiver(sema: &Sema<'_>, receiver: &ast::Expr) -> bool {
    receiver
        .syntax()
        .parent()
        .and_then(ast::MethodCallExpr::cast)
        .is_some_and(|call| {
            call.receiver().is_some_and(|written| {
                written.syntax().text_range() == receiver.syntax().text_range()
                    && sema.expr_adjustments(receiver).is_some_and(|adjustments| {
                        adjustments.iter().any(|adjustment| {
                            matches!(
                                adjustment.kind,
                                Adjust::Borrow(AutoBorrow::Ref(Mutability::Shared))
                            )
                        })
                    })
            })
        })
}

pub(crate) fn manual_flatten(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<bool, Reason> {
    let Some(loop_expr) = node::<ast::ForExpr>(source, span) else {
        return Ok(false);
    };
    let Some(ast::Pat::IdentPat(binding)) = loop_expr.pat() else {
        return Ok(false);
    };
    if binding.pat().is_some() {
        return Ok(false);
    }
    let Some(iterable) = loop_expr.iterable() else {
        return Ok(false);
    };
    if iterable
        .syntax()
        .descendants()
        .any(|node| ast::MacroCall::can_cast(node.kind()))
    {
        return Ok(false);
    }
    let Some(loop_body) = loop_expr.loop_body() else {
        return Ok(false);
    };
    let conditional = if let Some(statement) = loop_body.statements().next() {
        let Some(statement) = ast::ExprStmt::cast(statement.syntax().clone()) else {
            return Ok(false);
        };
        let Some(expression) = statement.expr() else {
            return Ok(false);
        };
        expression
    } else if let Some(expression) = loop_body.tail_expr() {
        expression
    } else {
        return Ok(false);
    };
    let ast::Expr::IfExpr(conditional) = conditional else {
        return Ok(false);
    };
    let Some(branch) = conditional.then_branch() else {
        return Ok(false);
    };
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let item = local.ty(sema.db).strip_references();
    if !canonical_type(sema, &item, "option::Option")
        && !canonical_type(sema, &item, "result::Result")
    {
        return Ok(false);
    }
    for path in branch
        .syntax()
        .descendants()
        .filter_map(ast::PathExpr::cast)
    {
        if local_of(sema, &ast::Expr::PathExpr(path))? == Some(local) {
            return Ok(false);
        }
    }
    Ok(true)
}
