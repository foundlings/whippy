use crate::extraction::{self, Container, Sema};
use ra_ap_hir::{Adt, Field, Local, Variant};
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

#[derive(PartialEq, Eq)]
struct FieldPlace<'db> {
    root: Local<'db>,
    fields: Vec<Field>,
}

fn field_place<'db>(sema: &Sema<'db>, mut expr: ast::Expr) -> Option<FieldPlace<'db>> {
    let mut fields = Vec::new();
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only field chains rooted at a local path name a supported place."
        )]
        match extraction::ungroup(expr)? {
            ast::Expr::FieldExpr(field) => {
                let member = sema.resolve_field(&field)?.left()?;
                let Variant::Struct(parent) = member.parent_def(sema.db) else {
                    return None;
                };
                expr = field.expr()?;
                // Reject automatic dereference and projections through unions.
                if sema.type_of_expr(&expr)?.original.as_adt()? != Adt::Struct(parent) {
                    return None;
                }
                fields.push(member);
            },
            path @ ast::Expr::PathExpr(_) => {
                fields.reverse();
                return Some(FieldPlace {
                    root: extraction::local(sema, path)?,
                    fields,
                });
            },
            _ => return None,
        }
    }
}

// A separate field is harmless only when a complete projection diverges
// from the guarded place. A use of the root or any prefix may mutate it.
fn field_untouched<'db>(
    sema: &Sema<'db>,
    block: &ast::BlockExpr,
    place: &FieldPlace<'db>,
    receiver: &ast::Expr,
) -> bool {
    block.syntax().descendants().all(|node| {
        if ast::MacroCall::can_cast(node.kind()) {
            return false;
        }
        let Some(path) = ast::PathExpr::cast(node) else {
            return true;
        };
        if receiver
            .syntax()
            .text_range()
            .contains_range(path.syntax().text_range())
        {
            return true;
        }
        match path.path().and_then(|name| sema.resolve_path(&name)) {
            None => return false,
            Some(ra_ap_hir::PathResolution::Local(local)) if local == place.root => {},
            Some(_) => return true,
        }
        let mut expr = ast::Expr::PathExpr(path);
        while let Some(parent) = expr.syntax().parent().and_then(ast::Expr::cast) {
            if !matches!(parent, ast::Expr::FieldExpr(_) | ast::Expr::ParenExpr(_)) {
                break;
            }
            expr = parent;
        }
        field_place(sema, expr).is_some_and(|other| {
            other
                .fields
                .iter()
                .zip(&place.fields)
                .any(|(left, right)| left != right)
        })
    })
}

fn field_panics(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<bool> {
    if call.name_ref()?.text() != "unwrap" {
        return None;
    }
    let receiver = call.receiver()?;
    if !matches!(receiver, ast::Expr::FieldExpr(_))
        || extraction::container(sema, call)? != Container::Option
    {
        return None;
    }
    let place = field_place(sema, receiver.clone())?;
    let block = call
        .syntax()
        .ancestors()
        .skip(1)
        .take_while(|node| !matches!(node.kind(), SyntaxKind::CLOSURE_EXPR | SyntaxKind::FN))
        .find_map(ast::BlockExpr::cast)?;
    let guard = block.syntax().parent().and_then(ast::IfExpr::cast)?;
    let taken = guard.then_branch()? == block;
    let ast::Expr::MethodCallExpr(test) = extraction::ungroup(guard.condition()?)? else {
        return None;
    };
    Some(
        matches!(
            (test.name_ref()?.text(), taken),
            ("is_none", true) | ("is_some", false)
        ) && extraction::container(sema, &test)? == Container::Option
            && field_place(sema, test.receiver()?)? == place
            && field_untouched(sema, &block, &place, &receiver),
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
