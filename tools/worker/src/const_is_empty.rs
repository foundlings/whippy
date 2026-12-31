//! Evaluate a written string or byte-string receiver through immutable locals.
use ra_ap_hir::{PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasAttrs};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let empty = value(sema, expression, 16)?.ok_or(Reason::UnknownConstValue)?;
    Ok(Answer::Holds(empty))
}

fn value(sema: &Sema<'_>, expression: ast::Expr, depth: u8) -> Result<Option<bool>, Reason> {
    let Some(next_depth) = depth.checked_sub(1) else {
        return Ok(None);
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only string and byte-string literals plus local paths provide known emptiness"
    )]
    match expression {
        ast::Expr::Literal(literal) => match literal.kind() {
            ast::LiteralKind::String(value) => value
                .value()
                .map(|value| Some(value.is_empty()))
                .map_err(|_invalid_escape| Reason::InvalidLiteral),
            ast::LiteralKind::ByteString(value) => value
                .value()
                .map(|value| Some(value.is_empty()))
                .map_err(|_invalid_escape| Reason::InvalidLiteral),
            ast::LiteralKind::IntNumber(_)
            | ast::LiteralKind::FloatNumber(_)
            | ast::LiteralKind::Byte(_)
            | ast::LiteralKind::Char(_)
            | ast::LiteralKind::CString(_)
            | ast::LiteralKind::Bool(_) => Ok(None),
        },
        ast::Expr::PathExpr(path) => {
            let path = path.path().ok_or(Reason::NoNode)?;
            let Some(PathResolution::Local(local)) = sema.resolve_path(&path) else {
                return Ok(None);
            };
            let source = local.primary_source(sema.db);
            if source.source.file_id.is_macro() || has_cfg_context(source.source.value.syntax()) {
                return Ok(None);
            }
            let Some(initializer) = crate::constant::initializer(sema, local) else {
                return Ok(None);
            };
            value(sema, initializer, next_depth)
        },
        _ => Ok(None),
    }
}

fn has_cfg_context(node: &ra_ap_syntax::SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ast::AnyHasAttrs::cast(ancestor).is_some_and(|owner| {
            owner.attrs().any(|attribute| {
                let Some(meta) = attribute.meta() else {
                    return false;
                };
                meta_has_cfg(&meta)
            })
        })
    })
}

fn meta_has_cfg(meta: &ast::Meta) -> bool {
    match meta {
        ast::Meta::CfgMeta(_) => true,
        ast::Meta::CfgAttrMeta(cfg_attr) => cfg_attr.metas().any(|meta| meta_has_cfg(&meta)),
        ast::Meta::PathMeta(_)
        | ast::Meta::TokenTreeMeta(_)
        | ast::Meta::KeyValueMeta(_)
        | ast::Meta::UnsafeMeta(_) => false,
    }
}
