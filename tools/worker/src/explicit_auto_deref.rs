use ra_ap_hir::{Adt, AsAssocItem, CallableKind, Function, Mutability, PathResolution, Type};
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::{Sema, ungroup};

fn written_type<'db>(sema: &Sema<'db>, written: &ast::Type) -> Option<Type<'db>> {
    if written
        .syntax()
        .descendants()
        .any(|node| ast::InferType::can_cast(node.kind()))
    {
        return None;
    }
    sema.resolve_type(written)
}

// A concrete impl can hide Self or a parameter in the trait declaration.
// Use the declared argument type before testing coercion stability.
fn declaration(sema: &Sema<'_>, function: Function) -> Option<Function> {
    let db = sema.db;
    let Some(trait_) = function
        .as_assoc_item(db)
        .and_then(|item| item.implemented_trait(db))
    else {
        return Some(function);
    };
    trait_.function(db, function.name(db))
}

fn closure_parameter<'db>(sema: &Sema<'db>, callee: ast::Expr, index: usize) -> Option<Type<'db>> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only a direct closure exposes its parameter syntax"
    )]
    let closure = match ungroup(callee)? {
        ast::Expr::ClosureExpr(closure) => closure,
        ast::Expr::PathExpr(path) => {
            let PathResolution::Local(local) = sema.resolve_path(&path.path()?)? else {
                return None;
            };
            let mut sources = local.sources(sema.db).into_iter();
            let source = sources.next()?.into_ident_pat()?;
            if sources.next().is_some() {
                return None;
            }
            let binding = source.syntax().parent().and_then(ast::LetStmt::cast)?;
            let ast::Expr::ClosureExpr(closure) = ungroup(binding.initializer()?)? else {
                return None;
            };
            closure
        },
        _ => return None,
    };
    let parameter = closure.param_list()?.params().nth(index)?;
    written_type(sema, &parameter.ty()?)
}

fn call_parameter<'db>(sema: &Sema<'db>, callee: ast::Expr, index: usize) -> Option<Type<'db>> {
    let callable = sema.resolve_expr_as_callable(&callee)?;
    let parameters = match callable.kind() {
        CallableKind::Function(function) => declaration(sema, function)?.assoc_fn_params(sema.db),
        CallableKind::Closure(_) => return closure_parameter(sema, callee, index),
        CallableKind::FnPtr | CallableKind::FnImpl(_) => callable.params(sema.db),
        CallableKind::TupleStruct(record) => {
            stable_field(sema, record.fields(sema.db).get(index)?)?;
            callable.params(sema.db)
        },
        CallableKind::TupleEnumVariant(variant) => {
            stable_field(sema, variant.fields(sema.db).get(index)?)?;
            callable.params(sema.db)
        },
    };
    parameters
        .into_iter()
        .nth(index)
        .map(|parameter| parameter.ty().clone())
}

fn stable_field(sema: &Sema<'_>, field: &ra_ap_hir::Field) -> Option<()> {
    let declared = field.ty(sema.db);
    let (target, _) = declared.as_reference()?;
    (!target.contains_unknown() && target.generic_params(sema.db).is_empty()).then_some(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CoercionContext {
    Direct,
    NestedShared,
    TypedMatch,
}

fn context(expression: &ast::Expr) -> (ast::Expr, CoercionContext) {
    let parent = expression.syntax().parent();
    if let Some(outer) = parent.clone().and_then(ast::RefExpr::cast)
        && outer.raw_token().is_none()
        && outer.mut_token().is_none()
        && matches!(expression, ast::Expr::RefExpr(inner) if inner.mut_token().is_none())
        && outer
            .syntax()
            .parent()
            .is_some_and(|node| ast::ArgList::can_cast(node.kind()))
    {
        return (ast::Expr::RefExpr(outer), CoercionContext::NestedShared);
    }
    if parent.and_then(ast::MatchArm::cast).is_some() {
        return (expression.clone(), CoercionContext::TypedMatch);
    }
    (expression.clone(), CoercionContext::Direct)
}

fn generic_return<'db>(
    sema: &Sema<'db>,
    expression: &ast::Expr,
    input: &Type<'db>,
    target: &Type<'db>,
) -> bool {
    let Some(parent) = expression.syntax().parent() else {
        return false;
    };
    let owner = if ast::ReturnExpr::can_cast(parent.kind()) {
        parent
            .ancestors()
            .skip(1)
            .find(|node| ast::Fn::can_cast(node.kind()) || ast::ClosureExpr::can_cast(node.kind()))
    } else {
        parent.parent().and_then(|block| block.parent())
    };
    owner.and_then(ast::Fn::cast).is_some()
        && target
            .try_rebase_into(sema.db, input)
            .is_some_and(|target| {
                input
                    .autoderef(sema.db)
                    .skip(1)
                    .any(|candidate| candidate == target)
            })
}

fn expected_type<'db>(sema: &Sema<'db>, expression: &ast::Expr) -> Option<Type<'db>> {
    let argument = expression
        .syntax()
        .ancestors()
        .take_while(|node| node == expression.syntax() || ast::ParenExpr::can_cast(node.kind()))
        .last()?;
    let parent = argument.parent()?;
    if let Some(arm) = ast::MatchArm::cast(parent.clone()) {
        let arms = arm.syntax().parent().and_then(ast::MatchArmList::cast)?;
        let match_expr = arms.syntax().parent().and_then(ast::MatchExpr::cast)?;
        let binding = match_expr.syntax().parent().and_then(ast::LetStmt::cast)?;
        return written_type(sema, &binding.ty()?);
    }
    if let Some(binding) = ast::LetStmt::cast(parent.clone()) {
        return written_type(sema, &binding.ty()?);
    }
    if let Some(field) = ast::RecordExprField::cast(parent.clone()) {
        let (declared, _, target) = sema.resolve_record_field(&field)?;
        stable_field(sema, &declared)?;
        return Some(target);
    }
    if let Some(list) = ast::ArgList::cast(parent.clone()) {
        let index = list.args().position(|arg| arg.syntax() == &argument)?;
        let outer = list.syntax().parent()?;
        if let Some(call) = ast::CallExpr::cast(outer.clone()) {
            return call_parameter(sema, call.expr()?, index);
        }
        let call = ast::MethodCallExpr::cast(outer)?;
        call.arg_list()?;
        let parameters =
            declaration(sema, sema.resolve_method_call(&call)?)?.params_without_self(sema.db);
        return parameters
            .into_iter()
            .nth(index)
            .map(|parameter| parameter.ty().clone());
    }
    let owner = if ast::ReturnExpr::can_cast(parent.kind()) {
        parent.ancestors().skip(1).find(|node| {
            ast::Fn::can_cast(node.kind()) || ast::ClosureExpr::can_cast(node.kind())
        })?
    } else {
        let block = ast::StmtList::cast(parent)?.syntax().parent()?;
        block.ancestors().skip(1).find(|node| {
            !ast::StmtList::can_cast(node.kind()) && !ast::BlockExpr::can_cast(node.kind())
        })?
    };
    let output = if let Some(closure) = ast::ClosureExpr::cast(owner.clone()) {
        closure.ret_type()?
    } else {
        ast::Fn::cast(owner)?.ret_type()?
    };
    written_type(sema, &output.ty()?)
}

fn coerces<'db>(sema: &Sema<'db>, source: &Type<'db>, target: &Type<'db>) -> bool {
    // A parameter's declared type can belong to a different function owner.
    // The coercion API requires both types to share an owner.
    target
        .try_rebase_into(sema.db, source)
        .is_some_and(|target| source.could_coerce_to(sema.db, &target))
}

fn direct_union_manually_drop(sema: &Sema<'_>, expression: &ast::Expr, ty: &Type<'_>) -> bool {
    let ast::Expr::FieldExpr(field) = expression else {
        return false;
    };
    crate::implicit_clone::builtin_type(sema, ty).as_deref()
        == Some("mem::manually_drop::ManuallyDrop")
        && field
            .expr()
            .and_then(|base| sema.type_of_expr(&base))
            .is_some_and(|info| {
                matches!(
                    info.original.strip_references().as_adt(),
                    Some(Adt::Union(_))
                )
            })
}

fn field_access(
    sema: &Sema<'_>,
    field: &ast::FieldExpr,
    input: &Type<'_>,
    base: &Type<'_>,
) -> bool {
    let Some(name) = field.name_ref() else {
        return false;
    };
    if sema.resolve_field(field).is_none() {
        return false;
    }
    for ty in input.autoderef(sema.db) {
        if &ty == base {
            return true;
        }
        match ty.as_adt() {
            Some(Adt::Union(_)) => return false,
            Some(Adt::Struct(record))
                if record
                    .fields(sema.db)
                    .iter()
                    .any(|field| field.name(sema.db).as_str() == name.text()) =>
            {
                return false;
            },
            _ => {},
        }
    }
    false
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let (mut inner, borrow) = if let ast::Expr::RefExpr(reference) = &expression {
        let referent = reference.expr().and_then(ungroup).ok_or(Reason::NoNode)?;
        let mutability = if reference.mut_token().is_some() {
            Mutability::Mut
        } else {
            Mutability::Shared
        };
        (referent, Some(mutability))
    } else {
        (expression.clone(), None)
    };
    let mut dereferences = 0_u8;
    while let ast::Expr::PrefixExpr(prefix) = &inner {
        if prefix.op_kind() != Some(ast::UnaryOp::Deref) {
            break;
        }
        dereferences = dereferences.saturating_add(1);
        inner = prefix.expr().and_then(ungroup).ok_or(Reason::NoNode)?;
    }
    let input = sema
        .type_of_expr(&inner)
        .ok_or(Reason::UnknownType)?
        .original;
    if matches!(inner, ast::Expr::MacroExpr(_))
        || input.contains_unknown()
        || input.strip_references().as_raw_ptr().is_some()
    {
        return Ok(Answer::Holds(false));
    }
    let output = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?;
    if borrow.is_none()
        && let Some(field) = expression
            .syntax()
            .ancestors()
            .skip(1)
            .find(|node| !ast::ParenExpr::can_cast(node.kind()))
            .and_then(ast::FieldExpr::cast)
    {
        // A direct union projection can require an explicit ManuallyDrop dereference.
        return Ok(Answer::Holds(
            !direct_union_manually_drop(sema, &inner, &input)
                && field_access(sema, &field, &input, &output.original),
        ));
    }
    let (coercion_site, context) = context(&expression);
    let Some(expected) = expected_type(sema, &coercion_site) else {
        return Ok(Answer::Holds(false));
    };
    let Some((target, mutability)) = expected.as_reference() else {
        return Ok(Answer::Holds(false));
    };
    // Use an independently written target. Generic placeholders do not prove that
    // removing the dereference preserves the inferred type.
    let block_like = matches!(
        inner,
        ast::Expr::BlockExpr(_)
            | ast::Expr::IfExpr(_)
            | ast::Expr::LoopExpr(_)
            | ast::Expr::MatchExpr(_)
    );
    if target.contains_unknown()
        || (!target.generic_params(sema.db).is_empty()
            && !generic_return(sema, &expression, &input, &target))
        || target.as_dyn_trait().is_some()
        || target.as_associated_type_parent_trait(sema.db).is_some()
        || !coerces(sema, &output.original, &expected)
        || block_like && !target.is_str() && !target.is_slice()
    {
        return Ok(Answer::Holds(false));
    }
    // Coercion cannot unsize an array through two or more reference layers.
    if target.is_slice()
        && input
            .as_reference_inner()
            .is_some_and(|inner| inner.is_reference())
        && input.strip_references().as_array(sema.db).is_some()
    {
        return Ok(Answer::Holds(false));
    }
    // A single built-in dereference normally forms a reborrow. In a
    // typed match the arm can remove a reference layer on a nested binding.
    let nested_match_binding = context == CoercionContext::TypedMatch
        && input
            .as_reference_inner()
            .is_some_and(|referent| referent.is_reference());
    if borrow.is_some()
        && dereferences == 1
        && input.is_reference()
        && context != CoercionContext::NestedShared
        && !nested_match_binding
    {
        return Ok(Answer::Holds(false));
    }
    let replacement = if let Some(borrow) = borrow {
        if input.is_reference()
            && (mutability == Mutability::Shared || input.is_mutable_reference())
        {
            input
        } else {
            input.add_reference(sema.db, borrow)
        }
    } else {
        input
    };
    Ok(Answer::Holds(
        replacement.is_reference() && coerces(sema, &replacement, &expected),
    ))
}
