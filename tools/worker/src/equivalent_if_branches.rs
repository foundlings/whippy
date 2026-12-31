//! Compare reversed path operands and consistently renamed loop locals.
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{Local, PathResolution};
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxToken,
    ast::{self, Expr, BinaryOp, ArithOp},
};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let branch = node::<ast::IfExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::ElseBranch::Block(right)) = branch.else_branch() else {
        return Err(Reason::NoNode);
    };
    let tail = |block: ast::BlockExpr| block.stmt_list()?.tail_expr();
    Ok(Answer::Holds(
        match (branch.then_branch().and_then(tail), tail(right)) {
            (Some(Expr::BinExpr(x)), Some(Expr::BinExpr(y))) => swapped(sema, &x, &y)?,
            (Some(Expr::ForExpr(x)), Some(Expr::ForExpr(y))) => renamed(sema, &x, &y)?,
            _ => false,
        },
    ))
}

fn swapped(sema: &Sema<'_>, x: &ast::BinExpr, y: &ast::BinExpr) -> Result<bool, Reason> {
    let (Some(Expr::PathExpr(a)), Some(Expr::PathExpr(b))) = (x.lhs(), x.rhs()) else {
        return Ok(false);
    };
    // The syntax rule has already checked both reversed paths.
    match x.op_kind().ok_or(Reason::NoNode)? {
        BinaryOp::CmpOp(op) => {
            Ok(y.op_kind() == Some(BinaryOp::CmpOp(crate::equal_operands::reverse(op))))
        },
        BinaryOp::ArithOp(
            ArithOp::Add | ArithOp::Mul | ArithOp::BitAnd | ArithOp::BitOr | ArithOp::BitXor,
        )
        | BinaryOp::LogicOp(_)
            if x.op_kind() == y.op_kind() =>
        {
            for path in [a, b] {
                let ty = sema
                    .type_of_expr(&Expr::PathExpr(path))
                    .ok_or(Reason::UnknownType)?
                    .original
                    .strip_references();
                if ty.contains_unknown() {
                    return Err(Reason::UnknownType);
                }
                if ty.as_builtin().is_none() {
                    return Ok(false);
                }
            }
            Ok(true)
        },
        BinaryOp::LogicOp(_) | BinaryOp::ArithOp(_) | BinaryOp::Assignment { .. } => Ok(false),
    }
}

fn local<'db>(sema: &Sema<'db>, token: &SyntaxToken) -> Result<Option<Local<'db>>, Reason> {
    let Some(parent) = token.parent() else {
        return Err(Reason::NoNode);
    };
    if ast::Name::can_cast(parent.kind())
        && let Some(binding) = parent.parent().and_then(ast::IdentPat::cast)
    {
        return sema.to_def(&binding).map(Some).ok_or(Reason::Unresolved);
    }
    if ast::NameRef::can_cast(parent.kind())
        && let Some(path) = parent
            .parent()
            .and_then(ast::PathSegment::cast)
            .and_then(|s| s.syntax().parent())
            .and_then(ast::Path::cast)
        && path
            .syntax()
            .parent()
            .is_some_and(|p| ast::PathExpr::can_cast(p.kind()))
        && let PathResolution::Local(value) = sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    {
        return Ok(Some(value));
    }
    Ok(None)
}

fn renamed(sema: &Sema<'_>, x: &ast::ForExpr, y: &ast::ForExpr) -> Result<bool, Reason> {
    fn tokens(expr: &ast::ForExpr) -> impl Iterator<Item = SyntaxToken> + use<> {
        expr.syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|t| t.kind() != ra_ap_syntax::SyntaxKind::WHITESPACE)
    }
    if x.syntax()
        .descendants()
        .chain(y.syntax().descendants())
        .any(|n| {
            ast::MacroCall::can_cast(n.kind())
                || ast::RecordExpr::can_cast(n.kind())
                || ast::ClosureExpr::can_cast(n.kind())
        })
    {
        return Ok(false);
    }
    let mut pairs = Vec::new();
    let mut rhs = tokens(y);
    for a in tokens(x) {
        let Some(b) = rhs.next() else {
            return Ok(false);
        };
        if a.kind() != b.kind() {
            return Ok(false);
        }
        match (local(sema, &a)?, local(sema, &b)?) {
            (Some(l), Some(r)) if a.parent().is_some_and(|p| ast::Name::can_cast(p.kind())) => {
                pairs.push((l, r))
            },
            (Some(l), Some(r)) if l == r || pairs.contains(&(l, r)) => {},
            (None, None) if a.text() == b.text() => {},
            _ => return Ok(false),
        }
    }
    Ok(rhs.next().is_none())
}
