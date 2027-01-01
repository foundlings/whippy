use ra_ap_hir::MacroKind;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::{Container, Sema, typed_container};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let function = crate::answer::node::<ast::Fn>(source, span).ok_or(Reason::NoNode)?;
    let definition = sema.to_def(&function).ok_or(Reason::Unresolved)?;
    if typed_container(sema, &definition.return_type(sema.db)) != Some(Container::Result) {
        return Ok(Answer::Holds(false));
    }
    let Some(body) = function.body() else {
        return Ok(Answer::Holds(false));
    };
    let is_panic = body.syntax().descendants().filter_map(ast::MacroCall::cast).any(|call| {
        if call.syntax().ancestors().skip(1).any(|ancestor| {
            let nested_function = ast::Fn::can_cast(ancestor.kind())
                && ancestor.text_range() != function.syntax().text_range();
            let const_block = ast::BlockExpr::cast(ancestor.clone())
                .is_some_and(|block| block.const_token().is_some());
            nested_function
                || ast::Const::can_cast(ancestor.kind())
                || ast::Static::can_cast(ancestor.kind())
                || const_block
        }) {
            return false;
        }
        let Some(item) = sema.resolve_macro_call(&call) else {
            return false;
        };
        if !item.module(sema.db).krate(sema.db).is_builtin(sema.db)
            || !matches!(item.kind(sema.db), MacroKind::Declarative | MacroKind::DeclarativeBuiltIn)
        {
            return false;
        }
        matches!(
            item.name(sema.db).as_str(),
            "panic" | "unimplemented" | "unreachable" | "assert" | "assert_eq" | "assert_ne"
        )
    });
    Ok(Answer::Holds(is_panic))
}
