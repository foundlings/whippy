use crate::extraction::{self, Container, Sema};
use ra_ap_hir::{Field, Local, TupleField};
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxKind, SyntaxNode,
    ast::{self, BinaryOp, ElseBranch, LogicOp, UnaryOp},
};
use whippy_evidence::{Answer, Reason, Span};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Value,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FieldSegment<'db> {
    Named(Field),
    Tuple(TupleField<'db>),
}

#[derive(Clone, PartialEq, Eq)]
struct FieldPlace<'db> {
    root: Local<'db>,
    fields: Vec<FieldSegment<'db>>,
}

fn field_place<'db>(sema: &Sema<'db>, mut expr: ast::Expr) -> Option<FieldPlace<'db>> {
    let mut fields = Vec::new();
    loop {
        match expr {
            ast::Expr::FieldExpr(field) => {
                let resolved = sema.resolve_field(&field)?;
                fields.push(if let Some(named) = resolved.left() {
                    FieldSegment::Named(*named)
                } else {
                    FieldSegment::Tuple(*resolved.right()?)
                });
                expr = field.expr()?;
            }
            ast::Expr::PathExpr(path) => {
                let ast::PathResolution::Local(root) = sema.resolve_path(&path.path()?)? else {
                    return None;
                };
                fields.reverse();
                return Some(FieldPlace { root, fields });
            }
            ast::Expr::ParenExpr(paren) => expr = paren.expr()?,
            _ => return None,
        }
    }
}

fn field_is_mutation(
    sema: &Sema<'_>,
    expr: ast::Expr,
    place: &FieldPlace<'_>,
) -> bool {
    let overlaps = |other: &FieldPlace<'_>| {
        if other.root != place.root {
            return false;
        }
        let common = other.fields.iter().zip(&place.fields).all(|(left, right)| left == right);
        common
    };
    let Some(other) = field_place(sema, expr.clone()) else {
        return false;
    };
    if !overlaps(&other) {
        return false;
    }
    expr.syntax().ancestors().skip(1).any(|parent| {
        if let Some(binary) = ast::BinExpr::cast(parent.clone()) {
            return binary.op_kind().is_some_and(|op| matches!(op, BinaryOp::Assignment { .. }))
                && binary.lhs().is_some_and(|lhs| lhs.syntax().text_range().contains_range(expr.syntax().text_range()));
        }
        false
    })
}

fn field_untouched(sema: &Sema<'_>, syntax: &SyntaxNode, place: &FieldPlace<'_>) -> bool {
    !syntax.descendants().any(|node| {
        ast::MacroCall::can_cast(node.kind())
            || ast::RefExpr::cast(node.clone()).is_some_and(|reference| {
                reference.mut_token().is_some()
                    && reference
                        .expr()
                        .and_then(|expr| field_place(sema, expr))
                        .is_some_and(|other| {
                            other.root == place.root
                                && other.fields.iter().zip(&place.fields).all(|(left, right)| left == right)
                        })
            })
            || ast::FieldExpr::cast(node.clone()).is_some_and(|field| {
                field_is_mutation(sema, ast::Expr::FieldExpr(field), place)
            })
            || ast::PathExpr::cast(node.clone()).is_some_and(|path| {
                !path
                    .syntax()
                    .parent()
                    .is_some_and(|parent| ast::FieldExpr::can_cast(parent.kind()))
                    && field_is_mutation(sema, ast::Expr::PathExpr(path), place)
            })
            || ast::MethodCallExpr::cast(node.clone()).is_some_and(|method| {
                let receiver = method.receiver();
                let overlaps = receiver
                    .and_then(|receiver| field_place(sema, receiver))
                    .is_some_and(|other| {
                        other.root == place.root
                            && other.fields.iter().zip(&place.fields).all(|(left, right)| left == right)
                    });
                overlaps
                    && !method.name_ref().is_some_and(|name| {
                        matches!(name.text(), "is_some" | "is_none" | "unwrap" | "expect")
                    })
            })
    })
}

fn field_panics(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<bool> {
    if selected(call)? != Side::Value {
        return None;
    }
    let place = field_place(sema, call.receiver()?)?;
    if place.fields.is_empty()
        || extraction::typed_container(sema, &sema.type_of_expr(&call.receiver()?)?.original)?
            != Container::Option
    {
        return None;
    }
    let block = call.syntax().ancestors().skip(1).find_map(ast::BlockExpr::cast)?;
    let guard = block.syntax().parent().and_then(ast::IfExpr::cast)?;
    let taken = guard.then_branch()? == block;
    let ast::Expr::MethodCallExpr(test) = extraction::ungroup(guard.condition()?)? else {
        return Some(false);
    };
    let checked = field_place(sema, test.receiver()?)?;
    let is_none = test.name_ref()?.text() == "is_none"
        && extraction::container(sema, &test)? == Container::Option;
    let is_some = test.name_ref()?.text() == "is_some"
        && extraction::container(sema, &test)? == Container::Option;
    Some(
        checked == place
            && ((is_none && taken) || (is_some && !taken))
            && field_untouched(sema, guard.condition()?.syntax(), &place)
            && field_untouched(sema, block.syntax(), &place),
    )
}

fn receiver<'db>(
    sema: &Sema<'db>,
    owner: Container,
    call: &ast::MethodCallExpr,
) -> Option<Local<'db>> {
    let receiver = extraction::ungroup(call.receiver()?)?;
    let expr = if let ast::Expr::MethodCallExpr(adapter) = receiver {
        if !matches!(adapter.name_ref()?.text(), "as_ref" | "as_mut")
            || extraction::container(sema, &adapter)? != owner
        {
            return None;
        }
        adapter.receiver()?
    } else {
        receiver
    };
    extraction::local(sema, expr)
}

fn test_side<'db>(
    sema: &Sema<'db>,
    test: &ast::MethodCallExpr,
    local: Local<'db>,
    owner: Container,
    taken: bool,
) -> Option<Side> {
    if extraction::local(sema, test.receiver()?)? != local
        || extraction::container(sema, test)? != owner
    {
        return None;
    }
    match (owner, test.name_ref()?.text(), taken) {
        (Container::Option, "is_some", true)
        | (Container::Option, "is_none", false)
        | (Container::Result, "is_ok", true)
        | (Container::Result, "is_err", false) => Some(Side::Value),
        (Container::Option, "is_none", true)
        | (Container::Option, "is_some", false)
        | (Container::Result, "is_err", true)
        | (Container::Result, "is_ok", false) => Some(Side::Error),
        _ => None,
    }
}

fn condition<'db>(
    sema: &Sema<'db>,
    condition: ast::Expr,
    local: Local<'db>,
    owner: Container,
    taken: bool,
) -> Option<Side> {
    if !untouched(sema, condition.syntax(), local, owner) {
        return None;
    }
    let mut required = vec![(condition, taken)];
    let mut side = None;
    while let Some((expr, taken)) = required.pop() {
        let expr = extraction::ungroup(expr)?;
        if let ast::Expr::PrefixExpr(prefix) = &expr
            && prefix.op_kind() == Some(UnaryOp::Not)
        {
            required.push((prefix.expr()?, !taken));
        } else if let ast::Expr::BinExpr(binary) = &expr
            && matches!(
                (binary.op_kind(), taken),
                (Some(BinaryOp::LogicOp(LogicOp::And)), true)
                    | (Some(BinaryOp::LogicOp(LogicOp::Or)), false)
            )
        {
            required.push((binary.rhs()?, taken));
            required.push((binary.lhs()?, taken));
        } else if let ast::Expr::MethodCallExpr(test) = expr
            && let Some(found) = test_side(sema, &test, local, owner, taken)
        {
            if side.is_some_and(|previous| previous != found) {
                return None;
            }
            side = Some(found);
        }
    }
    side
}

fn untouched<'db>(
    sema: &Sema<'db>,
    branch: &SyntaxNode,
    local: Local<'db>,
    owner: Container,
) -> bool {
    if !local.is_mut(sema.db) {
        return true;
    }
    // Any macro may use the binding even if its invocation does not name it.
    if branch
        .descendants()
        .any(|node| ast::MacroCall::can_cast(node.kind()))
    {
        return false;
    }
    branch
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .all(|path| {
            let syntax = path.syntax().clone();
            if extraction::local(sema, path.into()) != Some(local) {
                return true;
            }
            let call = syntax
                .ancestors()
                .skip(1)
                .find(|node| !ast::ParenExpr::can_cast(node.kind()))
                .and_then(ast::MethodCallExpr::cast);
            call.is_some_and(|method| {
                method.name_ref().is_some_and(|name| {
                    matches!(
                        name.text(),
                        "unwrap"
                            | "unwrap_err"
                            | "expect"
                            | "as_ref"
                            | "as_mut"
                            | "is_ok"
                            | "is_err"
                            | "is_some"
                            | "is_none"
                    )
                }) && extraction::container(sema, &method) == Some(owner)
            })
        })
}

fn selected(call: &ast::MethodCallExpr) -> Option<Side> {
    match call.name_ref()?.text() {
        "unwrap" | "expect" => Some(Side::Value),
        "unwrap_err" => Some(Side::Error),
        _ => None,
    }
}

pub(crate) fn directly_checked(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<bool> {
    let selected = selected(call)?;
    let owner = extraction::container(sema, call)?;
    let local = extraction::local(sema, call.receiver()?)?;
    let branch = call
        .syntax()
        .ancestors()
        .skip(1)
        .find_map(ast::BlockExpr::cast)?;
    let guard = branch.syntax().parent().and_then(ast::IfExpr::cast)?;
    let taken = guard.then_branch()? == branch;
    let ast::Expr::MethodCallExpr(test) = extraction::ungroup(guard.condition()?)? else {
        return Some(false);
    };
    Some(
        test_side(sema, &test, local, owner, taken) == Some(selected)
            && untouched(sema, branch.syntax(), local, owner),
    )
}

pub fn direct(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    Ok(Answer::Holds(directly_checked(sema, &call) == Some(true)))
}

fn check(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<bool> {
    let selected = selected(call)?;
    let owner = extraction::container(sema, call)?;
    let local = receiver(sema, owner, call)?;
    if extraction::typed_container(sema, &local.ty(sema.db))? != owner {
        return None;
    }
    let range = call.syntax().text_range();
    for ancestor in call.syntax().ancestors().skip(1) {
        if matches!(ancestor.kind(), SyntaxKind::CLOSURE_EXPR | SyntaxKind::FN) {
            break;
        }
        let Some(if_expr) = ast::IfExpr::cast(ancestor) else {
            continue;
        };
        let Some(then) = if_expr.then_branch() else {
            continue;
        };
        let (branch, taken) = if then.syntax().text_range().contains_range(range) {
            (then, true)
        } else if let Some(ElseBranch::Block(other)) = if_expr.else_branch()
            && other.syntax().text_range().contains_range(range)
        {
            (other, false)
        } else {
            continue;
        };
        if let Some(side) = condition(sema, if_expr.condition()?, local, owner, taken) {
            return Some(side != selected && untouched(sema, branch.syntax(), local, owner));
        }
    }
    Some(false)
}

fn borrowed_succeeds(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<bool> {
    let owner = extraction::container(sema, call)?;
    let local = receiver(sema, owner, call)?;
    let block = call
        .syntax()
        .ancestors()
        .skip(1)
        .find_map(ast::BlockExpr::cast)?;
    let guard = block.syntax().parent().and_then(ast::IfExpr::cast)?;
    if guard.then_branch()? != block {
        return Some(false);
    }
    let ast::Expr::MethodCallExpr(test) = extraction::ungroup(guard.condition()?)? else {
        return Some(false);
    };
    Some(
        test_side(sema, &test, local, owner, true) == Some(Side::Value)
            && untouched(sema, block.syntax(), local, owner),
    )
}

pub fn borrowed(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    Ok(Answer::Holds(
        borrowed_succeeds(sema, &call) == Some(true)
            || crate::checked_unwrap::projected(sema, &call) == Some(true),
    ))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    Ok(Answer::Holds(
        check(sema, &call) == Some(true) || field_panics(sema, &call) == Some(true),
    ))
}
