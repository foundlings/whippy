use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let Some(path) = associated_path(expression)? else {
        return Ok(Answer::Holds(false));
    };
    if deprecated_module_nan(&path) {
        return Ok(Answer::Holds(false));
    }
    let resolution = sema
        .resolve_path(&path)
        .ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Const(constant)) = resolution else {
        return Ok(Answer::Holds(false));
    };
    let Some(owner) = crate::epsilon::float_owner(sema, constant) else {
        return Ok(Answer::Holds(false));
    };
    let primitive = owner.name();
    let name = constant.name(sema.db).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(
        matches!(primitive.as_str(), "f32" | "f64") && name.as_str() == "NAN",
    ))
}

fn deprecated_module_nan(path: &ast::Path) -> bool {
    let spelling = path
        .syntax()
        .text()
        .to_string()
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect::<String>();
    matches!(
        spelling.as_str(),
        "std::f32::NAN"
            | "std::f64::NAN"
            | "std::f32::consts::NAN"
            | "std::f64::consts::NAN"
            | "::std::f32::NAN"
            | "::std::f64::NAN"
            | "::std::f32::consts::NAN"
            | "::std::f64::consts::NAN"
    )
}

fn associated_path(mut expression: ast::Expr) -> Result<Option<ast::Path>, Reason> {
    loop {
        match expression {
            ast::Expr::ParenExpr(paren) => {
                expression = paren.expr().ok_or(Reason::NoNode)?;
            },
            ast::Expr::RefExpr(reference) => {
                if reference.raw_token().is_some() {
                    return Ok(None);
                }
                expression = reference.expr().ok_or(Reason::NoNode)?;
            },
            ast::Expr::PathExpr(path) => return Ok(Some(path.path().ok_or(Reason::NoNode)?)),
            _ => return Ok(None),
        }
    }
}
