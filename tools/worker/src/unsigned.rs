//! Fixed-width unsigned arithmetic operands and the origins of their bounds.
use crate::answer::node;
use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{
    Answer, Constant, Reason, Span, UnsignedOperand, UnsignedOperands, UnsignedWidth,
};

type Sema<'a> = Semantics<'a, RootDatabase>;

fn width(ty: &Type<'_>) -> Option<UnsignedWidth> {
    UnsignedWidth::named(ty.as_builtin()?.name().as_str())
}

fn bare(mut expr: ast::Expr) -> Result<ast::Expr, Reason> {
    loop {
        expr = if let ast::Expr::ParenExpr(paren) = expr {
            paren.expr().ok_or(Reason::NoNode)?
        } else if let ast::Expr::RefExpr(reference) = expr {
            reference.expr().ok_or(Reason::NoNode)?
        } else {
            return Ok(expr);
        };
    }
}

fn standard_source(sema: &Sema<'_>, call: &ast::CallExpr) -> Option<UnsignedWidth> {
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    let PathResolution::Def(ModuleDef::Function(function)) = sema.resolve_path(&path.path()?)?
    else {
        return None;
    };
    let db = sema.db;
    if function.name(db).as_str() != "from" {
        return None;
    }
    let owner = match function.as_assoc_item(db)?.container(db) {
        AssocItemContainer::Trait(owner) => owner,
        AssocItemContainer::Impl(implementation) => implementation.trait_(db)?,
    };
    let krate = owner.module(db).krate(db);
    if !krate.is_builtin(db)
        || ModuleDef::Trait(owner)
            .canonical_path(db, krate.edition(db))
            .as_deref()
            != Some("convert::From")
    {
        return None;
    }
    let mut arguments = call.arg_list()?.args();
    let argument = arguments.next()?;
    if arguments.next().is_some() {
        return None;
    }
    width(&sema.type_of_expr(&argument)?.original)
}

fn builtin_maximum(sema: &Sema<'_>, path: &ast::PathExpr) -> Option<u128> {
    let PathResolution::Def(ModuleDef::Const(item)) = sema.resolve_path(&path.path()?)? else {
        return None;
    };
    let db = sema.db;
    if !item.module(db).krate(db).is_builtin(db) || item.name(db)?.as_str() != "MAX" {
        return None;
    }
    let AssocItemContainer::Impl(implementation) = item.as_assoc_item(db)?.container(db) else {
        return None;
    };
    if implementation.trait_(db).is_some() {
        return None;
    }
    Some(width(&implementation.self_ty(db))?.maximum())
}

fn operand(
    sema: &Sema<'_>,
    expr: ast::Expr,
    target: UnsignedWidth,
) -> Result<UnsignedOperand, Reason> {
    let expr = bare(expr)?;
    if let ast::Expr::CallExpr(call) = &expr {
        return Ok(match standard_source(sema, call) {
            Some(source) if source < target => UnsignedOperand::WidenedFrom(source),
            Some(_) | None => UnsignedOperand::OpaqueCall,
        });
    }
    if let ast::Expr::PathExpr(path) = &expr
        && let Some(value) = builtin_maximum(sema, path)
    {
        return Ok(UnsignedOperand::Exact(value));
    }
    if let ast::Expr::Literal(literal) = &expr
        && let ast::LiteralKind::IntNumber(number) = literal.kind()
    {
        return number
            .value()
            .map(UnsignedOperand::Exact)
            .map_err(|_invalid_integer| Reason::InvalidLiteral);
    }
    Ok(match crate::constant::of(sema, &expr)? {
        Constant::Integer(value) => match u128::try_from(value) {
            Ok(value) => UnsignedOperand::Exact(value),
            Err(_negative) => UnsignedOperand::Unknown,
        },
        Constant::Runtime => UnsignedOperand::Runtime,
        Constant::Unknown => UnsignedOperand::Unknown,
    })
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let binary = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let left = binary.lhs().ok_or(Reason::NoNode)?;
    let right = binary.rhs().ok_or(Reason::NoNode)?;
    let expression_width = |expr| {
        let ty = sema.type_of_expr(expr).ok_or(Reason::UnknownType)?.original;
        Ok(width(&ty.strip_references()))
    };
    let Some(width) = expression_width(&left)? else {
        return Ok(Answer::UnsignedOperands(None));
    };
    if expression_width(&right)? != Some(width) {
        return Ok(Answer::UnsignedOperands(None));
    }
    Ok(Answer::UnsignedOperands(Some(UnsignedOperands {
        width,
        left: operand(sema, left, width)?,
        right: operand(sema, right, width)?,
    })))
}
