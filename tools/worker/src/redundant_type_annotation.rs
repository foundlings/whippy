//! Compare concrete declared call outputs with written local annotations.
use ra_ap_hir::{GenericDef, Semantics};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use ra_ap_ide_db::RootDatabase;
use whippy_evidence::{Answer, Reason, Span};

pub(super) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let local = super::answer::node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let annotation = local.ty().ok_or(Reason::NoNode)?;
    let initializer = local.initializer().ok_or(Reason::NoNode)?;
    let written = sema.resolve_type(&annotation).ok_or(Reason::UnknownType)?;
    let output = match &initializer {
        ast::Expr::MethodCallExpr(call) => {
            let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
            let generic = GenericDef::Function(function);
            if !generic.type_params(sema.db).is_empty() || !generic.const_params(sema.db).is_empty() {
                return Ok(Answer::Holds(false));
            }
            function.ret_type(sema.db)
        },
        ast::Expr::CallExpr(call) => {
            let callee = call.expr().ok_or(Reason::NoNode)?;
            let callable = sema.resolve_expr_as_callable(&callee).ok_or(Reason::Unresolved)?;
            let Some(function) = callable.as_function() else {
                return Ok(Answer::Holds(false));
            };
            let generic = GenericDef::Function(function);
            if !generic.type_params(sema.db).is_empty() || !generic.const_params(sema.db).is_empty() {
                return Ok(Answer::Holds(false));
            }
            function.ret_type(sema.db)
        },
        ast::Expr::PathExpr(path) => {
            let written_name = annotation.syntax().text().to_string();
            let initialized_name = path.syntax().text().to_string();
            let primitive = ["bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64"];
            let same_primitive = primitive.iter().any(|name| {
                written_name.trim() == *name
                    && initialized_name.strip_prefix(name).is_some_and(|suffix| suffix.starts_with("::"))
            });
            return Ok(Answer::Holds(same_primitive));
        },
        ast::Expr::Literal(literal) => {
            let redundant = match literal.kind() {
                ast::LiteralKind::String(_) | ast::LiteralKind::Byte(_) | ast::LiteralKind::Char(_) | ast::LiteralKind::Bool(_) | ast::LiteralKind::CString(_) => true,
                ast::LiteralKind::IntNumber(number) => number.suffix().is_some(),
                ast::LiteralKind::FloatNumber(number) => number.suffix().is_some(),
                ast::LiteralKind::ByteString(_) => {
                    matches!(annotation, ast::Type::RefType(reference) if matches!(reference.ty(), Some(ast::Type::ArrayType(_))))
                },
                _ => false,
            };
            return Ok(Answer::Holds(redundant));
        },
        _ => return Ok(Answer::Holds(false)),
    };
    Ok(Answer::Holds(!output.contains_unknown() && written == output))
}
