//! Semantic checks for iterator consumers that may not terminate.
use crate::iterator_maps::{Container, Sema, bare, method_owner};
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::RangeItem};
use whippy_evidence::{Answer, Reason, Span};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Finiteness {
    Finite,
    MaybeInfinite,
    Infinite,
}

fn source_finiteness(sema: &Sema<'_>, expression: ast::Expr) -> Result<Finiteness, Reason> {
    let expression = bare(expression)?;
    match expression {
        ast::Expr::RangeExpr(range) => Ok(if range.end().is_none() {
            Finiteness::Infinite
        } else {
            Finiteness::Finite
        }),
        ast::Expr::CallExpr(call) => {
            let Some(path) = call.expr().and_then(|expr| crate::iterator_maps::written_path(&expr)) else {
                return Ok(Finiteness::Finite);
            };
            let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
            Ok(match resolution {
                PathResolution::Def(ModuleDef::Function(function))
                    if crate::definition::builtin_path(sema.db, ModuleDef::Function(function))
                        .as_deref() == Some("iter::repeat") => Finiteness::Infinite,
                _ => Finiteness::Finite,
            })
        },
        ast::Expr::MethodCallExpr(call) => {
            if method_owner(sema, &call)? != Some(Container::Iterator) {
                return Ok(Finiteness::Finite);
            }
            let name = call.name_ref().ok_or(Reason::NoNode)?.text();
            let receiver = call.receiver().ok_or(Reason::NoNode)?;
            let receiver_state = source_finiteness(sema, receiver)?;
            let argument_state = || -> Result<Finiteness, Reason> {
                let args = call.arg_list().ok_or(Reason::NoNode)?;
                let Some(arg) = args.args().next() else {
                    return Err(Reason::NoNode);
                };
                source_finiteness(sema, arg)
            };
            Ok(match name {
                "cycle" if receiver_state != Finiteness::Finite => Finiteness::Infinite,
                "chain" => match (receiver_state, argument_state()?) {
                    (Finiteness::Infinite, _) | (_, Finiteness::Infinite) => Finiteness::Infinite,
                    (Finiteness::MaybeInfinite, _) | (_, Finiteness::MaybeInfinite) => Finiteness::MaybeInfinite,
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
                "map" | "filter" | "filter_map" | "by_ref" | "cloned" | "rev"
                | "inspect" | "enumerate" | "peekable" | "fuse" | "skip"
                | "skip_while" if receiver_state != Finiteness::Finite => receiver_state,
                _ => Finiteness::Finite,
            })
        },
        _ => Ok(Finiteness::Finite),
    }
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let name = call.name_ref().ok_or(Reason::NoNode)?.text();
    if !matches!(name, "find" | "rfind" | "position" | "rposition" | "any" | "all")
        || method_owner(sema, &call)? != Some(Container::Iterator)
    {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    Ok(Answer::Holds(source_finiteness(sema, receiver)? != Finiteness::Finite))
}
