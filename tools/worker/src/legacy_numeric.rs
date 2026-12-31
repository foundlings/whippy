//! Resolve legacy modules and inherent integer bounds in the sysroot.
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast, ast::HasName};
use whippy_evidence::{Answer, Reason, Span};

fn resolve(sema: &Sema<'_>, path: &ast::Path) -> Option<Answer> {
    let db = sema.db;
    match sema.resolve_path(path)? {
        PathResolution::Def(ModuleDef::Function(f)) => {
            let bound = f.module(db).krate(db).is_builtin(db)
                && matches!(f.name(db).as_str(), "min_value" | "max_value")
                && f.as_assoc_item(db).is_some_and(|item| {
                    matches!(item.container(db), AssocItemContainer::Impl(owner)
                        if owner.trait_(db).is_none() && owner.self_ty(db).is_int_or_uint())
                });
            Some(Answer::Holds(bound))
        },
        PathResolution::Def(def @ (ModuleDef::Const(_) | ModuleDef::Module(_))) => {
            if let ModuleDef::Const(c) = def
                && c.as_assoc_item(db).is_some()
            {
                return Some(Answer::Listed(None));
            }
            let path = crate::definition::builtin_path(db, def)
                .map(|p| match p.strip_prefix("legacy_int_modules::") {
                    Some(inner) => inner.to_owned(),
                    None => p,
                })
                .filter(|p| {
                    let owner = p.split("::").next();
                    matches!(
                        owner,
                        Some(
                            "i8" | "i16"
                                | "i32"
                                | "i64"
                                | "i128"
                                | "isize"
                                | "u8"
                                | "u16"
                                | "u32"
                                | "u64"
                                | "u128"
                                | "usize"
                                | "f32"
                                | "f64"
                        )
                    ) && p.split("::").count() <= 2
                });
            Some(Answer::Listed(path))
        },
        PathResolution::Def(_)
        | PathResolution::Local(_)
        | PathResolution::TypeParam(_)
        | PathResolution::ConstParam(_)
        | PathResolution::SelfType(_)
        | PathResolution::BuiltinAttr(_)
        | PathResolution::ToolModule(_)
        | PathResolution::DeriveHelper(_) => Some(Answer::Listed(None)),
    }
}

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    file: ra_ap_vfs::FileId,
) -> Result<Answer, Reason> {
    if let Some(tree) = node::<ast::UseTree>(source, span) {
        return resolve(sema, &tree.path().ok_or(Reason::NoNode)?).ok_or(Reason::Unresolved);
    }
    if let Some(answer) = crate::macro_operand::written_operand(sema, source, span, |e| {
        let ast::Expr::PathExpr(expr) = e else {
            return None;
        };
        resolve(sema, &expr.path()?)
    }) {
        return Ok(answer);
    }
    let range = TextRange::new(span.start.into(), span.end.into());
    let Some(def) = source
        .syntax()
        .covering_element(range)
        .ancestors()
        .find_map(ast::MacroRules::cast)
    else {
        return Err(Reason::Unresolved);
    };
    let name = def.name().ok_or(Reason::NoNode)?;
    let tree = def.token_tree().ok_or(Reason::NoNode)?;
    for call in source
        .syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
    {
        if !call
            .path()
            .and_then(|p| p.segment()?.name_ref())
            .is_some_and(|n| n.text() == name.text())
        {
            continue;
        }
        let Some(item) = sema.resolve_macro_call(&call) else {
            continue;
        };
        if crate::macro_scope::local(sema, item, file).as_ref() != Some(&def) {
            continue;
        }
        let expansion = sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?;
        for path in expansion
            .value
            .descendants()
            .filter_map(ast::PathExpr::cast)
        {
            let mapped = |t| crate::template::mapped(sema, file, &tree, &t).map(|t| t.text_range());
            if path
                .syntax()
                .first_token()
                .and_then(mapped)
                .is_some_and(|t| t.start() == range.start())
                && path
                    .syntax()
                    .last_token()
                    .and_then(mapped)
                    .is_some_and(|t| t.end() == range.end())
            {
                return resolve(sema, &path.path().ok_or(Reason::NoNode)?)
                    .ok_or(Reason::Unresolved);
            }
        }
    }
    Ok(Answer::Listed(None))
}
