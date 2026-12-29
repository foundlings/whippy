//! Prove a Result variant from the branch's Boolean guard.
use crate::{
    answer::node,
    extraction::{Container, Sema, typed_container},
    fallback_borrow::mutated,
    iterator_maps::local_of,
};
use ra_ap_hir::Local;
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span, StandardItem};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Proof {
    Unknown,
    Success,
    Failure,
    Contradiction,
}

impl Proof {
    fn and(self, another: Self) -> Self {
        match (self, another) {
            (Self::Contradiction, _)
            | (_, Self::Contradiction)
            | (Self::Success, Self::Failure)
            | (Self::Failure, Self::Success) => Self::Contradiction,
            (Self::Unknown, proof) | (proof, Self::Unknown) => proof,
            (Self::Success, Self::Success) => Self::Success,
            (Self::Failure, Self::Failure) => Self::Failure,
        }
    }
}

fn plain(mut expression: ast::Expr) -> Result<ast::Expr, Reason> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expression)
}

fn standard(
    sema: &Sema<'_>,
    source: &SourceFile,
    call: &ast::MethodCallExpr,
    item: StandardItem,
) -> Result<bool, Reason> {
    let range = call.syntax().text_range();
    let span = Span {
        start: range.start().into(),
        end: range.end().into(),
    };
    Ok(matches!(
        crate::standard_item::of(sema, source, span, item)?,
        Answer::Holds(true)
    ))
}

fn prove<'db>(
    sema: &Sema<'db>,
    source: &SourceFile,
    expression: ast::Expr,
    local: Local<'db>,
    truth: bool,
) -> Result<Proof, Reason> {
    use ast::{ArithOp, BinaryOp, LogicOp};
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only supported Boolean expressions can prove Result state"
    )]
    match plain(expression)? {
        ast::Expr::BinExpr(binary)
            if matches!(
                (truth, binary.op_kind()),
                (
                    true,
                    Some(BinaryOp::LogicOp(LogicOp::And) | BinaryOp::ArithOp(ArithOp::BitAnd))
                ) | (
                    false,
                    Some(BinaryOp::LogicOp(LogicOp::Or) | BinaryOp::ArithOp(ArithOp::BitOr))
                )
            ) =>
        {
            let left = binary.lhs().ok_or(Reason::NoNode)?;
            let right = binary.rhs().ok_or(Reason::NoNode)?;
            if matches!(binary.op_kind(), Some(BinaryOp::ArithOp(_)))
                && ![&left, &right].into_iter().all(|operand| {
                    sema.type_of_expr(operand)
                        .is_some_and(|info| info.original.is_bool())
                })
            {
                return Ok(Proof::Unknown);
            }
            let left = prove(sema, source, left, local, truth)?;
            let right = prove(sema, source, right, local, truth)?;
            Ok(left.and(right))
        },
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Not) => prove(
            sema,
            source,
            prefix.expr().ok_or(Reason::NoNode)?,
            local,
            !truth,
        ),
        ast::Expr::MethodCallExpr(call) => {
            let name = call.name_ref().ok_or(Reason::NoNode)?;
            let (item, expects_success) = match name.text() {
                "is_ok" => (StandardItem::ResultIsOk, truth),
                "is_err" => (StandardItem::ResultIsErr, !truth),
                _ => return Ok(Proof::Unknown),
            };
            let receiver = plain(call.receiver().ok_or(Reason::NoNode)?)?;
            if local_of(sema, &receiver)? != Some(local) || !standard(sema, source, &call, item)? {
                return Ok(Proof::Unknown);
            }
            Ok(if expects_success {
                Proof::Success
            } else {
                Proof::Failure
            })
        },
        _ => Ok(Proof::Unknown),
    }
}

fn arm(expr: &ast::IfExpr, site: TextRange) -> Option<(ast::Expr, bool)> {
    let yes = expr.then_branch()?;
    if yes.syntax().text_range().contains_range(site) {
        return Some((yes.into(), true));
    }
    let no = match expr.else_branch()? {
        ast::ElseBranch::Block(block) => block.into(),
        ast::ElseBranch::IfExpr(branch) => ast::Expr::IfExpr(branch),
    };
    no.syntax()
        .text_range()
        .contains_range(site)
        .then_some((no, false))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let name = call.name_ref().ok_or(Reason::NoNode)?;
    let (item, requires) = match name.text() {
        "unwrap" => (StandardItem::ResultUnwrap, Proof::Success),
        "unwrap_err" => (StandardItem::ResultUnwrapErr, Proof::Failure),
        _ => return Ok(Answer::Holds(false)),
    };
    let receiver = plain(call.receiver().ok_or(Reason::NoNode)?)?;
    let Some(local) = local_of(sema, &receiver)? else {
        return Ok(Answer::Holds(false));
    };
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if typed_container(sema, &receiver_type) != Some(Container::Result) {
        return Ok(Answer::Holds(false));
    }
    if call
        .arg_list()
        .ok_or(Reason::NoNode)?
        .args()
        .next()
        .is_some()
        || !standard(sema, source, &call, item)?
    {
        return Ok(Answer::Holds(false));
    }

    let site = call.syntax().text_range();
    for guard in call
        .syntax()
        .ancestors()
        .skip(1)
        .take_while(|node| {
            !ast::Item::can_cast(node.kind()) && !ast::ClosureExpr::can_cast(node.kind())
        })
        .filter_map(ast::IfExpr::cast)
    {
        let Some((branch, truth)) = arm(&guard, site) else {
            continue;
        };
        let condition = guard.condition().ok_or(Reason::NoNode)?;
        if !condition
            .syntax()
            .descendants()
            .any(|node| ast::BinExpr::can_cast(node.kind()))
        {
            continue;
        }
        if prove(sema, source, condition.clone(), local, truth)? == requires
            && !mutated(sema, &condition)?.contains(&local)
            && !mutated(sema, &branch)?.contains(&local)
        {
            return Ok(Answer::Holds(true));
        }
    }
    Ok(Answer::Holds(false))
}
