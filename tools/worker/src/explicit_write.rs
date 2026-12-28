use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn standard_stream(sema: &Sema<'_>, mut destination: ast::Expr) -> Option<bool> {
    while let ast::Expr::ParenExpr(parentheses) = destination {
        destination = parentheses.expr()?;
    }
    let ast::Expr::CallExpr(destination) = destination else {
        return None;
    };
    if destination.arg_list()?.args().next().is_some() {
        return Some(false);
    }
    let ast::Expr::PathExpr(path) = destination.expr()? else {
        return None;
    };
    let PathResolution::Def(item @ ModuleDef::Function(_)) = sema.resolve_path(&path.path()?)?
    else {
        return None;
    };
    Some(
        crate::definition::builtin_path(sema.db, item).is_some_and(|path| {
            matches!(
                path.as_str(),
                "io::stdio::stdout" | "io::stdio::stderr" | "io::stdout" | "io::stderr"
            )
        }),
    )
}

fn method(sema: &Sema<'_>, write: &ast::MethodCallExpr) -> Option<bool> {
    if write.name_ref()?.text() != "write_fmt" || !standard_stream(sema, write.receiver()?)? {
        return Some(false);
    }
    let mut arguments = write.arg_list()?.args();
    let format = arguments.next()?;
    if arguments.next().is_some() {
        return Some(false);
    }
    if matches!(format, ast::Expr::FormatArgsExpr(_)) {
        return Some(true);
    }
    let ast::Expr::MacroExpr(format) = format else {
        return Some(false);
    };
    let call = format.macro_call()?;
    Some(matches!(
        crate::macro_operand::builtin_macro(sema, &call)?
            .name(sema.db)
            .as_str(),
        "format_args" | "format_args_nl"
    ))
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let unwrap = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let owner = ModuleDef::Function(unwrap)
        .module(db)
        .ok_or(Reason::Unresolved)?;
    if !owner.krate(db).is_builtin(db) || unwrap.name(db).as_str() != "unwrap" {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let answer = if let ast::Expr::MethodCallExpr(write) = receiver {
        method(sema, &write)
    } else if let ast::Expr::MacroExpr(macro_expr) = receiver {
        let call = macro_expr.macro_call().ok_or(Reason::NoNode)?;
        let name = crate::macro_operand::builtin_macro(sema, &call)
            .ok_or(Reason::Unresolved)?
            .name(db);
        if !matches!(name.as_str(), "write" | "writeln") {
            return Ok(Answer::Holds(false));
        }
        // These two standard macros supply the formatting arguments.
        // The no-message writeln arm delegates to a separate write macro.
        sema.expand_macro_call(&call).and_then(|root| {
            let write = root
                .value
                .descendants()
                .find_map(ast::MethodCallExpr::cast)?;
            if write.name_ref()?.text() != "write_fmt" {
                return None;
            }
            standard_stream(sema, write.receiver()?)
        })
    } else {
        None
    };
    Ok(Answer::Holds(answer == Some(true)))
}
