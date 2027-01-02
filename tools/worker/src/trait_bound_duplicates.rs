//! Resolved duplicate traits inside one written bound list.
use crate::answer::node;
use ra_ap_hir::{Semantics, Trait, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasGenericArgs};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn primitive_argument(argument: &ast::Type) -> bool {
    let ast::Type::PathType(path_type) = argument else {
        return false;
    };
    let Some(path) = path_type.path() else {
        return false;
    };
    path.qualifier().is_none()
        && path
            .segment()
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| {
                matches!(
                    name.text(),
                    "bool"
                        | "char"
                        | "f32"
                        | "f64"
                        | "i8"
                        | "i16"
                        | "i32"
                        | "i64"
                        | "i128"
                        | "isize"
                        | "u8"
                        | "u16"
                        | "u32"
                        | "u64"
                        | "u128"
                        | "usize"
                )
            })
}

fn span(range: ra_ap_syntax::TextRange) -> Span {
    Span {
        start: u32::from(range.start()),
        end: u32::from(range.end()),
    }
}

fn identity<'db>(
    sema: &Sema<'db>,
    bound: &ast::TypeBound,
) -> Result<Option<(Trait, Vec<Type<'db>>)>, Reason> {
    if bound.for_binder().is_some()
        || bound.question_mark_token().is_some()
        || bound.const_token().is_some()
        || bound.tilde_token().is_some()
        || bound.async_token().is_some()
    {
        return Ok(None);
    }
    let Some(ast::Type::PathType(ty)) = bound.ty() else {
        return Ok(None);
    };
    let path = ty.path().ok_or(Reason::NoNode)?;
    let segment = path.segment().ok_or(Reason::NoNode)?;
    // Parenthesized Fn inputs and outputs are separate from generic_arg_list.
    if segment.parenthesized_arg_list().is_some() || segment.return_type_syntax().is_some() {
        return Ok(None);
    }
    let trait_ = sema.resolve_trait(&path).ok_or(Reason::Unresolved)?;
    let mut arguments = Vec::new();
    if let Some(list) = segment.generic_arg_list() {
        for argument in list.generic_args() {
            let ast::GenericArg::TypeArg(argument) = argument else {
                return Ok(None);
            };
            let argument = argument.ty().ok_or(Reason::NoNode)?;
            if !primitive_argument(&argument) {
                return Ok(None);
            }
            let argument = sema.resolve_type(&argument).ok_or(Reason::UnknownType)?;
            if argument.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            if !argument.is_scalar() {
                return Ok(None);
            }
            arguments.push(argument);
        }
    }
    Ok(Some((trait_, arguments)))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, at: Span) -> Result<Answer, Reason> {
    let list = node::<ast::TypeBoundList>(source, at).ok_or(Reason::NoNode)?;
    let mut seen = Vec::new();
    let mut duplicates = Vec::new();
    for bound in list.bounds() {
        let Some((trait_, arguments)) = identity(sema, &bound)? else {
            continue;
        };
        if seen.iter().any(|(previous_trait, previous_arguments)| {
            *previous_trait == trait_ && *previous_arguments == arguments
        }) {
            duplicates.push(span(bound.syntax().text_range()));
        } else {
            seen.push((trait_, arguments));
        }
    }
    Ok(Answer::Spans(duplicates))
}

#[derive(PartialEq)]
enum Constraint<'db> {
    Plain,
    Item(Type<'db>),
    Constant(ra_ap_hir::Const, String),
}

/// Compare resolved traits and their written constraints.
pub fn repeated(
    sema: &Sema<'_>,
    source: &SourceFile,
    at: Span,
    other: Span,
) -> Result<Answer, Reason> {
    fn resolve<'db>(
        sema: &Sema<'db>,
        source: &SourceFile,
        at: Span,
    ) -> Result<Option<(Trait, Constraint<'db>)>, Reason> {
        let bound = node::<ast::TypeBound>(source, at).ok_or(Reason::NoNode)?;
        let Some(ast::Type::PathType(ty)) = bound.ty() else {
            return Ok(None);
        };
        let path = ty.path().ok_or(Reason::NoNode)?;
        let item = sema.resolve_trait(&path).ok_or(Reason::Unresolved)?;
        let segment = path.segment().ok_or(Reason::NoNode)?;
        let Some(list) = segment.generic_arg_list() else {
            return Ok(Some((item, Constraint::Plain)));
        };
        let mut args = list.generic_args();
        let Some(ast::GenericArg::AssocTypeArg(binding)) = args.next() else {
            return Ok(None);
        };
        if args.next().is_some() || binding.eq_token().is_none() {
            return Ok(None);
        }
        let name = binding.name_ref().ok_or(Reason::NoNode)?;
        if let Some(arg) = binding.const_arg() {
            let Some(ast::Expr::Literal(value)) = arg.expr() else {
                return Ok(None);
            };
            let digits = value.syntax().text().to_string();
            if !digits.bytes().all(|b| b.is_ascii_digit()) {
                return Ok(None);
            }
            let constant = item
                .items(sema.db)
                .into_iter()
                .find_map(|member| {
                    let ra_ap_hir::AssocItem::Const(c) = member else {
                        return None;
                    };
                    c.name(sema.db)
                        .is_some_and(|n| n.as_str() == name.text())
                        .then_some(c)
                })
                .ok_or(Reason::Unresolved)?;
            return Ok(Some((item, Constraint::Constant(constant, digits))));
        }
        if name.text() != "Item" {
            return Ok(None);
        }
        let ty = sema
            .resolve_type(&binding.ty().ok_or(Reason::NoNode)?)
            .ok_or(Reason::UnknownType)?;
        if ty.contains_unknown() {
            return Err(Reason::UnknownType);
        }
        Ok(Some((item, Constraint::Item(ty))))
    }
    let Some(first) = resolve(sema, source, at)? else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(
        resolve(sema, source, other)?.as_ref() == Some(&first),
    ))
}
