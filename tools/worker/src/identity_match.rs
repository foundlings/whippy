//! Type evidence for replacing a written match with its scrutinee.
use ra_ap_hir::{Adt, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Origin, Reason, Span};

pub fn preserved(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    if !value_context(expression.syntax()) {
        return Ok(Answer::Holds(false));
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other expressions do not have a scrutinee"
    )]
    let (subject, none_path) = match &expression {
        ast::Expr::MatchExpr(matching) => (matching.expr(), None),
        ast::Expr::IfExpr(branch) => {
            let Some(ast::Expr::LetExpr(condition)) = branch.condition() else {
                return Err(Reason::NoNode);
            };
            (condition.expr(), fallback_none(branch))
        },
        _ => return Err(Reason::NoNode),
    };
    let subject = subject.ok_or(Reason::NoNode)?;
    let result = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    let input = sema
        .type_of_expr(&subject)
        .ok_or(Reason::UnknownType)?
        .original;
    if result.contains_unknown() || input.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if let Some(path) = none_path {
        let Some(PathResolution::Def(ModuleDef::EnumVariant(variant))) = sema.resolve_path(&path)
        else {
            return Ok(Answer::Holds(false));
        };
        let db = sema.db;
        let enumeration = variant.parent_enum(db);
        if input.as_adt() != Some(Adt::Enum(enumeration))
            || enumeration.name(db).as_str() != "Option"
            || variant.name(db).as_str() != "None"
            || crate::definition::origin(db, enumeration.module(db).krate(db)) != Origin::Builtin
        {
            return Ok(Answer::Holds(false));
        }
    }
    // Explicit lifetime arguments may differ from inferred regions.
    let same_enum =
        matches!(input.as_adt(), Some(Adt::Enum(_))) && result.as_adt() == input.as_adt();
    Ok(Answer::Holds(
        result == input || (same_enum && result.could_unify_with_deeply(sema.db, &input)),
    ))
}

fn value_context(node: &ra_ap_syntax::SyntaxNode) -> bool {
    for parent in node.ancestors().skip(1) {
        if ast::LetStmt::can_cast(parent.kind()) || ast::Fn::can_cast(parent.kind()) {
            return true;
        }
        if ast::ExprStmt::can_cast(parent.kind())
            || ast::MatchArm::can_cast(parent.kind())
            || ast::ClosureExpr::can_cast(parent.kind())
            || ast::Item::can_cast(parent.kind())
        {
            return false;
        }
    }
    false
}

fn fallback_none(branch: &ast::IfExpr) -> Option<ast::Path> {
    let mut branch = branch.clone();
    let mut expr = loop {
        match branch.else_branch()? {
            ast::ElseBranch::IfExpr(inner) => branch = inner,
            ast::ElseBranch::Block(block) => break ast::Expr::BlockExpr(block),
        }
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only grouped paths can name None"
    )]
    loop {
        expr = match expr {
            ast::Expr::PathExpr(path) => {
                return path.path().filter(|path| path.syntax().text() == "None");
            },
            ast::Expr::ParenExpr(paren) => paren.expr()?,
            ast::Expr::BlockExpr(block) if block.modifier().is_none() => {
                let body = block.stmt_list()?;
                if body.statements().next().is_some() {
                    return None;
                }
                body.tail_expr()?
            },
            _ => return None,
        }
    }
}
