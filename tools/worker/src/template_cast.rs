use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use crate::template::{mapped, Scope};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, Direction, SyntaxKind, SyntaxToken, TextRange, ast};
use ra_ap_vfs::FileId;
use whippy_evidence::{Span, TemplateCast, Type};

/// When a substituted token belongs to the caller, the adjacent marker in
/// the definition is the source Clippy underlines.
fn fragment(keyword: &SyntaxToken, direction: Direction) -> Option<TextRange> {
    let next = |token: &SyntaxToken| {
        token
            .siblings_with_tokens(direction)
            .skip(1)
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .find(|token| !token.kind().is_trivia())
    };
    let first = next(keyword)?;
    let second = next(&first)?;
    let (dollar, name) = match direction {
        Direction::Prev => (second, first),
        Direction::Next => (first, second),
    };
    (dollar.kind() == SyntaxKind::DOLLAR && name.kind() == SyntaxKind::IDENT)
        .then(|| dollar.text_range().cover(name.text_range()))
}

fn direct_integer(sema: &Semantics<'_, RootDatabase>, operand: &ast::Expr) -> bool {
    if let ast::Expr::Literal(literal) = operand {
        return matches!(literal.kind(), ast::LiteralKind::IntNumber(_));
    }
    if let ast::Expr::PrefixExpr(prefix) = operand {
        return prefix.op_kind() == Some(ast::UnaryOp::Neg)
            && matches!(prefix.expr(), Some(ast::Expr::Literal(_)));
    }
    let ast::Expr::PathExpr(path) = operand else {
        return false;
    };
    let Some(path) = path.path() else {
        return false;
    };
    path.segment()
        .and_then(|segment| segment.name_ref())
        .is_some_and(|name| matches!(name.text(), "MIN" | "MAX"))
        && matches!(
            path.qualifier().and_then(|base| sema.resolve_path(&base)),
            Some(PathResolution::Def(ModuleDef::BuiltinType(_)))
        )
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    file: FileId,
    definition: &ast::MacroRules,
    cast: &ast::CastExpr,
) -> Option<TemplateCast> {
    if Scope::Cast.generated(cast.syntax()) {
        return None;
    }
    let template = definition.token_tree()?;
    let keyword = mapped(sema, file, &template, &cast.as_token()?)?;
    let start = mapped(sema, file, &template, &cast.syntax().first_token()?)
        .map(|token| token.text_range())
        .or_else(|| fragment(&keyword, Direction::Prev))?;
    let end = mapped(sema, file, &template, &cast.syntax().last_token()?)
        .map(|token| token.text_range())
        .or_else(|| fragment(&keyword, Direction::Next))?;
    if start.start() >= keyword.text_range().start()
        || end.end() <= keyword.text_range().end()
        || !template
            .syntax()
            .text_range()
            .contains_range(start.cover(end))
    {
        return None;
    }
    let operand = cast.expr()?;
    let source = sema.type_of_expr(&operand)?.original;
    let builtin = source.as_builtin();
    let source = crate::types::convert(sema.db, &source, 4);
    if !(matches!(source, Type::Float(_))
        || matches!(source, Type::Integer(_)) && direct_integer(sema, &operand))
    {
        return None;
    }
    let target = sema.type_of_expr(&cast.clone().into())?.original;
    let sign_loss = if target.as_builtin().is_some_and(|ty| ty.is_uint()) {
        crate::cast_sign::risk(sema, operand, builtin, whippy_evidence::CastModel::Values)
    } else {
        Ok(false)
    };
    // A runtime invocation may generate a constant around a nested invocation.
    let constant = sema
        .ancestors_with_macros(cast.syntax().clone())
        .any(|node| {
            matches!(
                node.kind(),
                SyntaxKind::CONST
                    | SyntaxKind::STATIC
                    | SyntaxKind::CONST_ARG
                    | SyntaxKind::ARRAY_TYPE
                    | SyntaxKind::VARIANT
            ) || matches!(node.kind(), SyntaxKind::FN | SyntaxKind::BLOCK_EXPR)
                && node
                    .children_with_tokens()
                    .any(|token| token.kind() == SyntaxKind::CONST_KW)
        });
    Some(TemplateCast {
        constant,
        sign_loss,
        at: Span {
            start: start.start().into(),
            end: end.end().into(),
        },
        source,
        target: crate::types::convert(sema.db, &target, 4),
    })
}
