//! Resolve receiver types and inferred parameters, including through standard macros.
use crate::{
    extraction::{self, Sema},
    macro_operand,
};
use ra_ap_hir::Mutability;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, AsciiReceiver, AsciiScalar, ReferenceKind, Reason, Span};

fn argument(sema: &Sema<'_>, expr: ast::Expr) -> Option<ast::Expr> {
    if let ast::Expr::MethodCallExpr(call) = expr {
        return call.arg_list()?.args().next();
    }
    let ast::Expr::MacroExpr(mac) = expr else {
        return None;
    };
    let call = mac.macro_call()?;
    if macro_operand::builtin_macro(sema, &call)?
        .name(sema.db)
        .as_str()
        != "matches"
    {
        return None;
    }
    let expanded = sema.expand_macro_call(&call)?.value;
    expanded
        .descendants()
        .find_map(ast::MatchExpr::cast)?
        .expr()
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let Some(mut expr) = macro_operand::written_operand(sema, source, span, |e| argument(sema, e))
    else {
        return Ok(Answer::AsciiReceiver(None));
    };
    loop {
        expr = extraction::ungroup(expr).ok_or(Reason::NoNode)?;
        if let ast::Expr::RefExpr(reference) = &expr {
            expr = reference.expr().ok_or(Reason::NoNode)?;
        } else if let ast::Expr::PrefixExpr(prefix) = &expr
            && prefix.op_kind() == Some(ast::UnaryOp::Deref)
        {
            expr = prefix.expr().ok_or(Reason::NoNode)?;
        } else {
            break;
        }
    }
    let mut ty = sema
        .type_of_expr(&expr)
        .ok_or(Reason::UnknownType)?
        .original;
    let mut layers = Vec::new();
    while let Some((inner, kind)) = ty.as_reference() {
        layers.push(match kind {
            Mutability::Shared => ReferenceKind::Shared,
            Mutability::Mut => ReferenceKind::Mutable,
        });
        ty = inner;
    }
    let scalar = if ty.is_char() {
        AsciiScalar::Character
    } else if ty.as_builtin().is_some_and(|b| b.name().as_str() == "u8") {
        AsciiScalar::Byte
    } else if ty.is_unknown() {
        return Err(Reason::UnknownType);
    } else {
        return Ok(Answer::AsciiReceiver(None));
    };
    let inferred_parameter = extraction::local(sema, expr).and_then(|local| {
        let binding = local.primary_source(sema.db);
        let pat = binding.as_ident_pat()?;
        let param = ast::Param::cast(pat.syntax().parent()?)?;
        if param.ty().is_some() || binding.source.file_id != sema.hir_file_for(source.syntax()) {
            return None;
        }
        let range = param.syntax().text_range();
        Some((
            Span {
                start: range.start().into(),
                end: range.end().into(),
            },
            layers,
        ))
    });
    Ok(Answer::AsciiReceiver(Some(AsciiReceiver {
        scalar,
        inferred_parameter,
    })))
}
