//! Resolve complete array fill loops and their stable assigned values.
use ra_ap_hir::{Local, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasArgList, HasLoopBody, RangeItem},
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn local<'db>(sema: &Sema<'db>, expression: &ast::Expr) -> Result<Option<Local<'db>>, Reason> {
    let ast::Expr::PathExpr(path) = expression else {
        return Ok(None);
    };
    match sema
        .resolve_path(&path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?
    {
        PathResolution::Local(local) => Ok(Some(local)),
        PathResolution::Def(_)
        | PathResolution::TypeParam(_)
        | PathResolution::ConstParam(_)
        | PathResolution::SelfType(_)
        | PathResolution::BuiltinAttr(_)
        | PathResolution::ToolModule(_)
        | PathResolution::DeriveHelper(_) => Ok(None),
    }
}

fn collection_element<'db>(
    sema: &Sema<'db>,
    expression: &ast::Expr,
) -> Result<Option<ra_ap_hir::Type<'db>>, Reason> {
    let ty = sema
        .type_of_expr(expression)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(ty
        .as_array(sema.db)
        .map(|(element, _)| element)
        .or_else(|| ty.as_slice()))
}

fn stable_value<'db>(
    sema: &Sema<'db>,
    value: &ast::Expr,
    binding: Local<'db>,
) -> Result<bool, Reason> {
    if let ast::Expr::PathExpr(_) = value {
        let Some(value_local) = local(sema, value)? else {
            return Ok(false);
        };
        if value_local == binding || value_local.is_mut(sema.db) {
            return Ok(false);
        }
    } else if !matches!(value, ast::Expr::Literal(_)) {
        return Ok(false);
    }
    let ty = sema
        .type_of_expr(value)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(ty.is_copy(sema.db))
}

fn standard_len(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if call.name_ref().is_none_or(|name| name.text() != "len")
        || call
            .arg_list()
            .is_none_or(|args| args.args().next().is_some())
    {
        return Ok(false);
    }
    let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    Ok(function.name(sema.db).as_str() == "len"
        && function.module(sema.db).krate(sema.db).is_builtin(sema.db))
}

fn indexed_fill<'db>(
    sema: &Sema<'db>,
    loop_: &ast::ForExpr,
    binding: Local<'db>,
    source: &ast::Expr,
    index: &ast::Expr,
    value: &ast::Expr,
) -> Result<bool, Reason> {
    let ast::Expr::RangeExpr(range) = loop_.iterable().ok_or(Reason::NoNode)? else {
        return Ok(false);
    };
    if range.op_kind() != Some(ast::RangeOp::Exclusive)
        || range
            .start()
            .is_none_or(|start| start.syntax().text().to_string() != "0")
    {
        return Ok(false);
    }
    let Some(end) = range.end() else {
        return Ok(false);
    };
    let ast::Expr::MethodCallExpr(len) = end else {
        return Ok(false);
    };
    if !standard_len(sema, &len)? {
        return Ok(false);
    }
    let receiver = len.receiver().ok_or(Reason::NoNode)?;
    let (Some(source_local), Some(receiver_local)) =
        (local(sema, source)?, local(sema, &receiver)?)
    else {
        return Ok(false);
    };
    if source_local != receiver_local || local(sema, index)? != Some(binding) {
        return Ok(false);
    }
    let Some(element) = collection_element(sema, source)? else {
        return Ok(false);
    };
    Ok(element.is_copy(sema.db) && stable_value(sema, value, binding)?)
}

fn direct_fill<'db>(
    sema: &Sema<'db>,
    loop_: &ast::ForExpr,
    binding: Local<'db>,
    value: &ast::Expr,
) -> Result<bool, Reason> {
    let iterable = loop_.iterable().ok_or(Reason::NoNode)?;
    let source = match iterable {
        ast::Expr::RefExpr(reference) if reference.mut_token().is_some() => {
            reference.expr().ok_or(Reason::NoNode)?
        },
        ast::Expr::PathExpr(path) => ast::Expr::PathExpr(path),
        ast::Expr::RefExpr(_) => return Ok(false),
        _ => return Ok(false),
    };
    let Some(element) = collection_element(sema, &source)? else {
        return Ok(false);
    };
    if !element.is_copy(sema.db) {
        return Ok(false);
    }
    stable_value(sema, value, binding)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let loop_ = crate::answer::node::<ast::ForExpr>(source, span).ok_or(Reason::NoNode)?;
    if !crate::written_msrv::supports(loop_.syntax(), (1, 50, 0))? {
        return Ok(Answer::Holds(false));
    }
    let Some(ast::Pat::IdentPat(pattern)) = loop_.pat() else {
        return Ok(Answer::Holds(false));
    };
    let binding = sema.to_def(&pattern).ok_or(Reason::Unresolved)?;
    let body = loop_.loop_body().ok_or(Reason::NoNode)?;
    let statements = body
        .stmt_list()
        .ok_or(Reason::NoNode)?
        .statements()
        .collect::<Vec<_>>();
    let [ast::Stmt::ExprStmt(statement)] = statements.as_slice() else {
        return Ok(Answer::Holds(false));
    };
    let Some(ast::Expr::BinExpr(assignment)) = statement.expr() else {
        return Ok(Answer::Holds(false));
    };
    if assignment.op_kind() != Some(ast::BinaryOp::Assignment { op: None }) {
        return Ok(Answer::Holds(false));
    }
    let value = assignment.rhs().ok_or(Reason::NoNode)?;
    let holds = match assignment.lhs().ok_or(Reason::NoNode)? {
        ast::Expr::IndexExpr(index) => {
            let (Some(base), Some(subscript)) = (index.base(), index.index()) else {
                return Ok(Answer::Holds(false));
            };
            indexed_fill(sema, &loop_, binding, &base, &subscript, &value)?
        },
        ast::Expr::PrefixExpr(dereference)
            if dereference
                .op_token()
                .is_some_and(|token| token.text() == "*") =>
        {
            let Some(target) = dereference.expr() else {
                return Ok(Answer::Holds(false));
            };
            local(sema, &target)? == Some(binding) && direct_fill(sema, &loop_, binding, &value)?
        },
        _ => false,
    };
    Ok(Answer::Holds(holds))
}
