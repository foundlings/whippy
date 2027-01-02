//! Recognize standard `dbg!` invocations passed to standard printing macros.
use ra_ap_hir::{Macro, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn standard_macro(sema: &Sema<'_>, call: &ast::MacroCall, expected: &str) -> Option<Macro> {
    let item = sema.resolve_macro_call(call)?;
    let krate = item.module(sema.db).krate(sema.db);
    (krate.is_builtin(sema.db)
        && item.name(sema.db).as_str() == expected
        && !item.is_proc_macro())
    .then_some(item)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let inner = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let inner_item = sema.resolve_macro_call(&inner).ok_or(Reason::Unresolved)?;
    if !inner_item.module(sema.db).krate(sema.db).is_builtin(sema.db)
        || inner_item.name(sema.db).as_str() != "dbg"
        || inner_item.is_proc_macro()
    {
        return Ok(Answer::Holds(false));
    }

    let outer = inner
        .syntax()
        .ancestors()
        .skip(1)
        .find_map(ast::MacroCall::cast)
        .ok_or(Reason::Unresolved)?;
    let Some(outer_item) = sema.resolve_macro_call(&outer) else {
        return Err(Reason::Unresolved);
    };
    let name = outer_item.name(sema.db);
    if !matches!(name.as_str(), "print" | "println" | "eprint" | "eprintln") {
        return Ok(Answer::Holds(false));
    }
    if standard_macro(sema, &outer, name.as_str()).is_none() {
        return Ok(Answer::Holds(false));
    }

    Ok(Answer::Holds(true))
}
