use ra_ap_hir::MacroKind;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::{Container, Sema, typed_container};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let function = crate::answer::node::<ast::Fn>(source, span).ok_or(Reason::NoNode)?;
    let ty = function
        .ret_type()
        .and_then(|r| r.ty())
        .ok_or(Reason::NoNode)?;
    let ret = sema.resolve_type(&ty).ok_or(Reason::UnknownType)?;
    if typed_container(sema, &ret) != Some(Container::Result) {
        return Ok(Answer::Holds(false));
    }
    let Some(body) = function.body() else {
        return Ok(Answer::Holds(false));
    };
    let mut unresolved = false;
    let is_panic = body
        .syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .any(|call| {
            if call
                .syntax()
                .ancestors()
                .skip(1)
                .take_while(|n| n != function.syntax())
                .any(|ancestor| {
                    let nested_function = ast::Fn::can_cast(ancestor.kind())
                        && ancestor.text_range() != function.syntax().text_range();
                    let const_block = ast::BlockExpr::cast(ancestor.clone())
                        .is_some_and(|block| block.const_token().is_some());
                    nested_function
                        || ast::Const::can_cast(ancestor.kind())
                        || ast::Static::can_cast(ancestor.kind())
                        || const_block
                })
            {
                return false;
            }
            let Some(item) = sema.resolve_macro_call(&call) else {
                unresolved = true;
                return false;
            };
            if !item.module(sema.db).krate(sema.db).is_builtin(sema.db)
                || !matches!(
                    item.kind(sema.db),
                    MacroKind::Declarative | MacroKind::DeclarativeBuiltIn
                )
            {
                return false;
            }
            matches!(
                item.name(sema.db).as_str(),
                "panic" | "panic_2015" | "panic_2021" | "assert" | "assert_eq" | "assert_ne"
            )
        });
    if unresolved && !is_panic {
        return Err(Reason::Unresolved);
    }
    Ok(Answer::Holds(is_panic))
}
