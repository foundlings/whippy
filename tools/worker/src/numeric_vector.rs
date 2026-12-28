//! Flat vec lists have one shared element type. A single suffix or expression
//! can constrain every other element, so validate the entire list first.
use ra_ap_hir::{BuiltinType, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, AstToken, SyntaxKind, ast};
use whippy_evidence::{Answer, Origin, Reason, Span};

pub fn elements(
    sema: &Semantics<'_, RootDatabase>,
    invocation: &ast::MacroExpr,
) -> Result<Answer, Reason> {
    let call = invocation.macro_call().ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    if item.name(sema.db).as_str() != "vec"
        || crate::definition::origin(sema.db, item.module(sema.db).krate(sema.db))
            != Origin::Builtin
    {
        return Ok(Answer::Spans(Vec::new()));
    }
    let ty = sema
        .type_of_expr(&ast::Expr::MacroExpr(invocation.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    let element = ty
        .type_arguments()
        .next()
        .and_then(|arg| arg.as_builtin())
        .ok_or(Reason::UnknownType)?;
    let tree = call.token_tree().ok_or(Reason::NoNode)?;
    let close = tree.right_delimiter_token().ok_or(Reason::NoNode)?;
    let mut spans = Vec::new();
    for (index, part) in tree
        .syntax()
        .children_with_tokens()
        .filter(|part| !part.kind().is_trivia())
        .skip(1)
        .enumerate()
    {
        let token = part.into_token().ok_or(Reason::UnknownNumericOrigin)?;
        if token == close {
            break;
        }
        if index % 2 == 1 {
            if token.kind() != SyntaxKind::COMMA {
                return Err(Reason::UnknownNumericOrigin);
            }
            continue;
        }
        let range = token.text_range();
        let independent = if element == BuiltinType::i32() {
            ast::IntNumber::cast(token).is_some_and(|number| number.suffix().is_none())
        } else {
            element.is_f64()
                && ast::FloatNumber::cast(token).is_some_and(|number| number.suffix().is_none())
        };
        if !independent {
            return Err(Reason::UnknownNumericOrigin);
        }
        spans.push(Span {
            start: range.start().into(),
            end: range.end().into(),
        });
    }
    Ok(Answer::Spans(spans))
}
