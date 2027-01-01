use ra_ap_hir::{ModuleDef, FieldSource, HasSource, PathResolution, Semantics, Variant};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, ast, ast::HasAttrs};
use whippy_evidence::{Answer, Reason, Span, Type};

fn lint_is_suppressed(node: &SyntaxNode) -> bool {
    node.ancestors()
        .filter_map(|ancestor| {
            ast::IdentPat::cast(ancestor.clone())
                .map(|pattern| pattern.attrs().collect::<Vec<_>>())
                .or_else(|| {
                    ast::LetStmt::cast(ancestor.clone())
                        .map(|statement| statement.attrs().collect::<Vec<_>>())
                })
                .or_else(|| {
                    ast::Param::cast(ancestor.clone())
                        .map(|parameter| parameter.attrs().collect::<Vec<_>>())
                })
                .or_else(|| {
                    ast::RecordField::cast(ancestor).map(|field| field.attrs().collect::<Vec<_>>())
                })
        })
        .flatten()
        .any(|attribute| {
            let Some((name, args)) = attribute.as_simple_call() else {
                return false;
            };
            if !matches!(name.as_str(), "allow" | "expect") {
                return false;
            }
            let mut path = String::new();
            for element in args.syntax().children_with_tokens() {
                if element.kind().is_trivia() {
                    continue;
                }
                match element.as_token().map(|token| token.text()) {
                    Some("(") => {},
                    Some("," | ")") => {
                        if path == "clippy::used_underscore_binding" {
                            return true;
                        }
                        path.clear();
                    },
                    Some("=") | None => return false,
                    Some(token) => path.push_str(token),
                }
            }
            false
        })
}

fn definition_suppresses(
    sema: &Semantics<'_, RootDatabase>,
    local: ra_ap_hir::Local<'_>,
) -> Result<bool, Reason> {
    let sources = local.sources(sema.db);
    if sources.is_empty() {
        return Err(Reason::Unresolved);
    }
    Ok(sources.into_iter().any(|source| {
        let Some(pattern) = source.as_ident_pat() else {
            return false;
        };
        lint_is_suppressed(pattern.syntax())
    }))
}

fn projected_field_use(
    sema: &Semantics<'_, RootDatabase>,
    cursor: &SyntaxNode,
    field: &ast::FieldExpr,
) -> Result<Option<SyntaxNode>, Reason> {
    let base = field.expr().ok_or(Reason::NoNode)?;
    if base.syntax().text_range() != cursor.text_range() {
        return Ok(None);
    }
    let info = sema.type_of_expr(&base).ok_or(Reason::UnknownType)?;
    if info.original.is_unknown() {
        return Err(Reason::UnknownType);
    }
    if info.adjusted.is_none() {
        Ok(Some(field.syntax().clone()))
    } else {
        Ok(None)
    }
}

fn primitive_compound_target(
    sema: &Semantics<'_, RootDatabase>,
    lhs: &ast::Expr,
) -> Result<bool, Reason> {
    let ty = sema.type_of_expr(lhs).ok_or(Reason::UnknownType)?.original;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(matches!(
        crate::types::convert(sema.db, &ty, 1),
        Type::Integer(_) | Type::Float(_)
    ))
}

fn used(sema: &Semantics<'_, RootDatabase>, path: &ast::PathExpr) -> Result<bool, Reason> {
    let mut cursor = path.syntax().clone();
    loop {
        let Some(parent) = cursor.parent() else {
            return Ok(true);
        };
        if ast::ParenExpr::can_cast(parent.kind()) {
            cursor = parent;
            continue;
        }
        if let Some(field) = ast::FieldExpr::cast(parent.clone()) {
            match projected_field_use(sema, &cursor, &field)? {
                Some(projected) => {
                    cursor = projected;
                    continue;
                },
                None => return Ok(true),
            }
        }
        if let Some(binary) = ast::BinExpr::cast(parent.clone())
            && let Some(ast::BinaryOp::Assignment { op }) = binary.op_kind()
        {
            let lhs = binary.lhs().ok_or(Reason::NoNode)?;
            if lhs.syntax().text_range() != cursor.text_range() {
                return Ok(true);
            }
            return match op {
                None => Ok(false),
                Some(_) => Ok(!primitive_compound_target(sema, &lhs)?),
            };
        }
        return Ok(true);
    }
}

pub(crate) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    if let Some(field) = crate::answer::node::<ast::FieldExpr>(source, span) {
        return field_of(sema, &field);
    }
    let path = crate::answer::node::<ast::PathExpr>(source, span).ok_or(Reason::NoNode)?;
    let written = path.path().ok_or(Reason::NoNode)?;
    let reference = written
        .segment()
        .and_then(|segment| segment.name_ref())
        .ok_or(Reason::NoNode)?;
    let text = reference.text();
    let name = text.strip_prefix("r#").unwrap_or(text);
    if written.qualifier().is_some()
        || written.coloncolon_token().is_some()
        || !name.starts_with('_')
        || name.starts_with("__")
    {
        return Ok(Answer::Holds(false));
    }
    let local = match sema.resolve_path(&written) {
        Some(PathResolution::Local(local)) => local,
        Some(_) => return Ok(Answer::Holds(false)),
        None => return Err(Reason::Unresolved),
    };
    if definition_suppresses(sema, local)? {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(used(sema, &path)?))
}

fn field_of(
    sema: &Semantics<'_, RootDatabase>,
    expression: &ast::FieldExpr,
) -> Result<Answer, Reason> {
    let name = expression.name_ref().ok_or(Reason::NoNode)?;
    let text = name.text();
    let name = text.strip_prefix("r#").unwrap_or(text);
    if !name.starts_with('_') || name.starts_with("__") {
        return Ok(Answer::Holds(false));
    }
    let Some(field) = sema
        .resolve_field(expression)
        .and_then(|resolved| resolved.left())
    else {
        return Err(Reason::Unresolved);
    };
    let variant = field.parent_def(sema.db);
    let adt = variant.adt(sema.db);
    let scope = sema.scope(expression.syntax()).ok_or(Reason::Unresolved)?;
    if adt.module(sema.db).krate(sema.db) != scope.krate()
        || !matches!(variant, Variant::Struct(_) | Variant::Union(_))
    {
        return Ok(Answer::Holds(false));
    }
    let declaration = field.source(sema.db).ok_or(Reason::Unresolved)?;
    let FieldSource::Named(declaration) = declaration.value else {
        return Ok(Answer::Holds(false));
    };
    if lint_is_suppressed(declaration.syntax()) {
        return Ok(Answer::Holds(false));
    }
    let ty = field.ty(sema.db);
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let path = ty
        .as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)));
    Ok(Answer::Holds(
        path.as_deref() != Some("marker::PhantomData"),
    ))
}
