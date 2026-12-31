use crate::option_transform::{Container, Proof, Site, closure, empty_blocks, forwards, one};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::option_as_ref_deref",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Projection {
    pub message: String,
    pub replacement: String,
}

fn deref(expr: ast::Expr) -> Option<ast::Expr> {
    let ast::Expr::PrefixExpr(prefix) = crate::extraction::ungroup(expr)? else {
        return None;
    };
    (prefix.op_kind()? == ast::UnaryOp::Deref).then(|| prefix.expr())?
}

fn view(name: &str) -> bool {
    matches!(
        name,
        "deref"
            | "deref_mut"
            | "as_str"
            | "as_mut_str"
            | "as_slice"
            | "as_mut_slice"
            | "as_c_str"
            | "as_os_str"
            | "as_path"
    )
}

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<(Site, Projection)> {
    if call.name_ref()?.text() != "map" {
        return None;
    }
    let ast::Expr::MethodCallExpr(borrow) = call.receiver()? else {
        return None;
    };
    let (method, hint) = match borrow.name_ref()?.text() {
        "as_ref" => ("as_ref", "as_deref"),
        "as_mut" => ("as_mut", "as_deref_mut"),
        _ => return None,
    };
    let receiver = borrow.receiver()?;
    let argument = one(call)?;
    let mut proofs = vec![
        Proof::named_method(call, Container::Option, "map"),
        Proof::named_method(&borrow, Container::Option, method),
        Proof::unadjusted(&receiver, Container::Option),
    ];
    let item = whippy_evidence::StandardItem::DerefProjection;
    if let ast::Expr::PathExpr(path) = &argument {
        if !view(path.path()?.segment()?.name_ref()?.text()) {
            return None;
        }
        proofs.push(Proof::standard(path, item));
    } else {
        let (parameter, body) = closure(argument.clone())?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Other callback bodies cannot establish a dereference"
        )]
        match empty_blocks(body)? {
            ast::Expr::RefExpr(reference)
                if reference.raw_token().is_none()
                    && reference.mut_token().is_some() == (method == "as_mut") =>
            {
                forwards(parameter, deref(deref(reference.expr()?)?)?)?;
            },
            ast::Expr::MethodCallExpr(inner)
                if view(inner.name_ref()?.text()) && inner.arg_list()?.args().next().is_none() =>
            {
                forwards(parameter, inner.receiver()?)?;
                proofs.push(Proof::standard(&inner, item));
            },
            _ => return None,
        }
    }
    let site = Site::new(
        call.syntax(),
        &LINT,
        "redundant Option dereference mapping",
        proofs,
    )
    .with_minimum(call.syntax(), (1, 40))?;
    let edit = Projection {
        message: format!(
            "called `.{method}().map({})` on an `Option` value",
            argument.syntax().text()
        ),
        replacement: format!("{}.{hint}()", receiver.syntax().text()),
    };
    Some((site, edit))
}

#[cfg(test)]
#[path = "tests/option_as_ref_deref.rs"]
mod tests;
