//! Direct standard-library map chains and their compatible fallbacks.
use crate::{answer::node, definition, fallback_borrow};
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxNode, ast,
    ast::{HasArgList, HasAttrs},
};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

type Sema<'a> = Semantics<'a, RootDatabase>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Container {
    Option,
    Result,
}

enum Fallback {
    Eager,
    Lazy,
}

fn container(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<Option<Container>, Reason> {
    let definition = definition::method(sema, call).ok_or(Reason::Unresolved)?;
    let Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        ..
    } = definition
    else {
        return Ok(None);
    };
    Ok(match path.as_str() {
        "option::Option" => Some(Container::Option),
        "result::Result" => Some(Container::Result),
        _ => None,
    })
}

fn one_argument(call: &ast::MethodCallExpr) -> Result<ast::Expr, Reason> {
    let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
    let argument = arguments.next().ok_or(Reason::NoNode)?;
    if arguments.next().is_some() {
        return Err(Reason::NoNode);
    }
    Ok(argument)
}

fn bare(mut expr: ast::Expr) -> Result<ast::Expr, Reason> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expr)
}

fn result_available(node: &SyntaxNode) -> Result<bool, Reason> {
    for meta in node
        .ancestors()
        .filter_map(ast::Fn::cast)
        .flat_map(|function| function.attrs())
        .filter_map(|attribute| attribute.meta())
    {
        let Some(path) = meta.path() else {
            continue;
        };
        if !path
            .segment()
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == "msrv")
            || !path
                .qualifier()
                .and_then(|path| path.as_single_name_ref())
                .is_some_and(|name| name.text() == "clippy")
        {
            continue;
        }
        let ast::Meta::KeyValueMeta(meta) = meta else {
            return Err(Reason::InvalidLiteral);
        };
        let Some(ast::Expr::Literal(literal)) = meta.expr() else {
            return Err(Reason::InvalidLiteral);
        };
        let ast::LiteralKind::String(text) = literal.kind() else {
            return Err(Reason::InvalidLiteral);
        };
        let version = text.value().map_err(|_escape| Reason::InvalidLiteral)?;
        let mut parts = version.split('.');
        let mut part = || {
            parts
                .next()
                .ok_or(Reason::InvalidLiteral)?
                .parse::<u16>()
                .map_err(|_number| Reason::InvalidLiteral)
        };
        let major = part()?;
        let minor = part()?;
        if let Some(patch) = parts.next() {
            patch
                .parse::<u16>()
                .map_err(|_number| Reason::InvalidLiteral)?;
        }
        if parts.next().is_some() {
            return Err(Reason::InvalidLiteral);
        }
        return Ok((major, minor) >= (1, 41));
    }
    Ok(true)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let method = call.name_ref().ok_or(Reason::NoNode)?;
    let name = method.text();
    if !matches!(name, "unwrap_or" | "unwrap_or_else" | "unwrap_or_default") {
        return Ok(Answer::Holds(false));
    }
    let ast::Expr::MethodCallExpr(map) = bare(call.receiver().ok_or(Reason::NoNode)?)? else {
        return Ok(Answer::Holds(false));
    };
    if map.name_ref().ok_or(Reason::NoNode)?.text() != "map" {
        return Ok(Answer::Holds(false));
    }
    let Some(owner) = container(sema, &map)? else {
        return Ok(Answer::Holds(false));
    };
    if container(sema, &call)? != Some(owner) {
        return Ok(Answer::Holds(false));
    }
    if owner == Container::Result && !result_available(call.syntax())? {
        return Ok(Answer::Holds(false));
    }
    if name == "unwrap_or_default" {
        let receiver = bare(map.receiver().ok_or(Reason::NoNode)?)?;
        if matches!(receiver, ast::Expr::MacroExpr(_))
            || call
                .arg_list()
                .ok_or(Reason::NoNode)?
                .args()
                .next()
                .is_some()
        {
            return Ok(Answer::Holds(false));
        }
        let output = sema
            .type_of_expr(&ast::Expr::MethodCallExpr(call))
            .ok_or(Reason::Unresolved)?
            .original;
        return Ok(Answer::Holds(!output.is_bool() && !output.is_unknown()));
    }
    let fallback = if name == "unwrap_or" {
        Fallback::Eager
    } else {
        Fallback::Lazy
    };
    let fallback_arg = bare(one_argument(&call)?)?;
    if matches!(fallback_arg, ast::Expr::MacroExpr(_))
        || matches!(bare(one_argument(&map)?)?, ast::Expr::MacroExpr(_))
    {
        return Ok(Answer::Holds(false));
    }
    let conflict = match fallback {
        Fallback::Eager => fallback_borrow::eager(sema, call.syntax(), &fallback_arg)?,
        Fallback::Lazy => {
            fallback_borrow::lazy(sema, &map.receiver().ok_or(Reason::NoNode)?, &fallback_arg)?
        },
    };
    Ok(Answer::Holds(!conflict))
}
