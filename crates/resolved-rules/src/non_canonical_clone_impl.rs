use crate::trait_impl::{Location, Site, automatically_derived};
use crate::implicit_return::LINT as IMPLICIT_RETURN;
use ra_ap_syntax::{AstNode, ast, ast::HasName};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::non_canonical_clone_impl",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(implementation: &ast::Impl, method: &ast::Fn) -> Option<Site> {
    let name = method.name()?;
    if !matches!(name.text(), "clone" | "clone_from") || automatically_derived(implementation) {
        return None;
    }
    let body = method.body()?;
    let (range, message, required_allow) = if name.text() == "clone_from" {
        (
            crate::code_range(method.syntax()),
            "unnecessary implementation of `clone_from` on a `Copy` type",
            None,
        )
    } else {
        let required_allow = match canonical(&body) {
            CloneBody::Canonical => return None,
            CloneBody::ExplicitReturn => Some(&IMPLICIT_RETURN),
            CloneBody::Other => None,
        };
        (
            body.syntax().text_range(),
            "non-canonical implementation of `clone` on a `Copy` type",
            required_allow,
        )
    };
    let mut site = Site::new(
        implementation,
        ImplementationCheck::CloneOnCopy,
        Location::Direct(range),
        &LINT,
        message,
    );
    if name.text() == "clone_from" {
        site.body_edit = Some(crate::trait_impl::BodyEdit {
            range: crate::code_range(method.syntax()),
            replacement: String::new(),
        });
    }
    site.required_allow = required_allow;
    Some(site)
}

enum CloneBody {
    Canonical,
    ExplicitReturn,
    Other,
}

fn canonical(body: &ast::BlockExpr) -> CloneBody {
    let Some(list) = body.stmt_list() else {
        return CloneBody::Other;
    };
    let mut statements = list.statements();
    let value = match (statements.next(), list.tail_expr()) {
        (None, value) => value,
        (Some(ast::Stmt::ExprStmt(statement)), None) if statements.next().is_none() => {
            statement.expr()
        },
        _ => None,
    };
    match value.and_then(ungroup) {
        Some(ast::Expr::ReturnExpr(ret)) if ret.expr().is_some_and(dereferences_self) => {
            CloneBody::ExplicitReturn
        },
        Some(value) => {
            if dereferences_self(value) {
                CloneBody::Canonical
            } else {
                CloneBody::Other
            }
        },
        None => CloneBody::Other,
    }
}

fn dereferences_self(value: ast::Expr) -> bool {
    let Some(ast::Expr::PrefixExpr(deref)) = ungroup(value) else {
        return false;
    };
    deref.op_kind() == Some(ast::UnaryOp::Deref)
        && matches!(deref.expr().and_then(ungroup), Some(ast::Expr::PathExpr(path))
        if path.path().and_then(|path| path.as_single_name_ref()).is_some_and(|name| name.text() == "self"))
}

fn ungroup(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expr {
        expr = group.expr()?;
    }
    Some(expr)
}

#[cfg(test)]
#[path = "tests/non_canonical_clone_impl.rs"]
mod tests;
