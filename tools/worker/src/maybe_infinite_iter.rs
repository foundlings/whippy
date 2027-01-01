//! Semantic checks for iterator consumers that may not terminate.
use crate::iterator_maps::{Container, Sema, bare, method_owner};

use ra_ap_syntax::{AstNode, SourceFile, ast, ast::RangeItem};
use whippy_evidence::{Answer, Reason, Span};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Finiteness {
    Finite,
    MaybeInfinite,
    Infinite,
}

fn source_finiteness(
    sema: &Sema<'_>,
    source: &SourceFile,
    expression: ast::Expr,
) -> Result<Finiteness, Reason> {
    let expression = bare(expression)?;
    match expression {
        ast::Expr::RangeExpr(range) => Ok(if range.end().is_none() {
            Finiteness::Infinite
        } else {
            Finiteness::Finite
        }),
        ast::Expr::CallExpr(call) => {
            let range = call.syntax().text_range();
            let span = Span {
                start: range.start().into(),
                end: range.end().into(),
            };
            Ok(
                if matches!(
                    crate::vector::standard_repeat(sema, source, span)?,
                    Answer::Holds(true)
                ) {
                    Finiteness::Infinite
                } else {
                    Finiteness::Finite
                },
            )
        },
        ast::Expr::BlockExpr(block) => match block.tail_expr() {
            Some(expr) => source_finiteness(sema, source, expr),
            None => Ok(Finiteness::Finite),
        },
        ast::Expr::RefExpr(reference) => {
            source_finiteness(sema, source, reference.expr().ok_or(Reason::NoNode)?)
        },
        ast::Expr::MethodCallExpr(call) => {
            if method_owner(sema, &call)? != Some(Container::Iterator) {
                return Ok(Finiteness::Finite);
            }
            let name_ref = call.name_ref().ok_or(Reason::NoNode)?;
            let name = name_ref.text();
            let receiver = call.receiver().ok_or(Reason::NoNode)?;
            let receiver_state = source_finiteness(sema, source, receiver)?;
            let argument_state = || -> Result<Finiteness, Reason> {
                source_finiteness(sema, source, crate::iterator_maps::argument(&call)?)
            };
            Ok(match name {
                "cycle" => Finiteness::Infinite,
                "chain" => match (receiver_state, argument_state()?) {
                    (Finiteness::Infinite, _) | (_, Finiteness::Infinite) => Finiteness::Infinite,
                    (Finiteness::MaybeInfinite, _) | (_, Finiteness::MaybeInfinite) => {
                        Finiteness::MaybeInfinite
                    },
                    _ => Finiteness::Finite,
                },
                "zip" => match (receiver_state, argument_state()?) {
                    (Finiteness::Infinite, Finiteness::Infinite) => Finiteness::Infinite,
                    (Finiteness::Finite, _) | (_, Finiteness::Finite) => Finiteness::Finite,
                    _ => Finiteness::MaybeInfinite,
                },
                "scan" | "take_while" if receiver_state != Finiteness::Finite => {
                    Finiteness::MaybeInfinite
                },
                "flat_map" | "map" | "filter" | "filter_map" | "by_ref" | "cloned" | "rev"
                | "inspect" | "enumerate" | "peekable" | "fuse" | "skip" | "skip_while"
                    if receiver_state != Finiteness::Finite =>
                {
                    receiver_state
                },
                _ => Finiteness::Finite,
            })
        },
        _ => Ok(Finiteness::Finite),
    }
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let name_ref = call.name_ref().ok_or(Reason::NoNode)?;
    let name = name_ref.text();
    if method_owner(sema, &call)? != Some(Container::Iterator) {
        return Ok(Answer::Holds(false));
    }
    let state = source_finiteness(sema, source, call.receiver().ok_or(Reason::NoNode)?)?;
    let search = matches!(
        name,
        "find" | "rfind" | "position" | "rposition" | "any" | "all"
    );
    Ok(Answer::Holds(
        state == Finiteness::MaybeInfinite || (search && state == Finiteness::Infinite),
    ))
}
