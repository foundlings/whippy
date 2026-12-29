//! Establish whether a written cast preserves a raw pointer's exact type.
use ra_ap_hir::{HasAttrs, HasSource, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast, ast::HasAttrs as _};
use whippy_evidence::Reason;

pub fn check(sema: &Semantics<'_, RootDatabase>, cast: ast::CastExpr) -> Result<bool, Reason> {
    let Some(ast::Type::PtrType(target)) = cast.ty() else {
        return Ok(false);
    };
    let pointee = target.ty().ok_or(Reason::NoNode)?;
    for part in pointee.syntax().descendants() {
        if ast::InferType::can_cast(part.kind()) {
            return Ok(false);
        }
        if let Some(path) = ast::PathType::cast(part).and_then(|part| part.path()) {
            match sema.resolve_path(&path) {
                Some(PathResolution::Def(ModuleDef::TypeAlias(_))) => {
                    return Ok(false);
                },
                Some(PathResolution::Def(ModuleDef::Adt(adt)))
                    if adt.source(sema.db).is_some_and(|source| {
                        source.value.attrs().any(|attr| {
                            matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr"))
                        })
                    }) =>
                {
                    return Ok(false);
                },
                Some(PathResolution::Def(definition))
                    if HasAttrs::attrs(definition, sema.db).cfgs(sema.db).is_some() =>
                {
                    return Ok(false);
                },
                Some(_) => {},
                None => return Err(Reason::Unresolved),
            }
        }
    }

    let operand = cast.expr().ok_or(Reason::NoNode)?;
    let mut inner = operand.clone();
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only parentheses and casts extend the written operand chain"
        )]
        match inner {
            ast::Expr::ParenExpr(group) => inner = group.expr().ok_or(Reason::NoNode)?,
            ast::Expr::CastExpr(cast) => {
                let written = cast.ty().ok_or(Reason::NoNode)?;
                // Inference can give an unresolved cast the outer cast's target type.
                for path in written
                    .syntax()
                    .descendants()
                    .filter_map(ast::PathType::cast)
                {
                    let path = path.path().ok_or(Reason::NoNode)?;
                    if sema.resolve_path(&path).is_none() {
                        return Err(Reason::Unresolved);
                    }
                }
                inner = cast.expr().ok_or(Reason::NoNode)?;
            },
            _ => break,
        }
    }
    let input = sema
        .type_of_expr(&operand)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::CastExpr(cast))
        .ok_or(Reason::UnknownType)?
        .original;
    if input.contains_unknown() || output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(input.is_raw_ptr() && input == output)
}
