use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, HasName},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::uninit_vec",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let ast::Expr::MethodCallExpr(set_len) = ast::Expr::cast(node.clone())? else {
        return None;
    };
    let args = set_len.arg_list()?;
    let mut values = args.args();
    let length = values.next()?;
    if values.next().is_some()
        || set_len.name_ref()?.text() != "set_len"
        || crate::vector::zero(&length)
    {
        return None;
    }
    let receiver = set_len.receiver()?;
    let binding = crate::vector::simple_name(&receiver)?.text().to_owned();
    let statements = set_len
        .syntax()
        .ancestors()
        .filter_map(ast::ExprStmt::cast)
        .collect::<Vec<_>>();
    let statement = statements.last()?;
    if statements.len() > 1
        && !statement
            .syntax()
            .text()
            .to_string()
            .trim_start()
            .starts_with("unsafe")
    {
        return None;
    }
    let previous = statement
        .syntax()
        .siblings(ra_ap_syntax::Direction::Prev)
        .skip(1)
        .find_map(ast::Stmt::cast)?;
    let mut site = Site::new(
        &LINT,
        set_len.syntax().text_range(),
        "setting vector length immediately after allocation",
    );
    site.standard(set_len.syntax().text_range(), StandardItem::VecSetLen);
    match previous {
        ast::Stmt::LetStmt(local) => {
            let ast::Pat::IdentPat(pat) = local.pat()? else {
                return None;
            };
            if pat.name()?.text() != binding {
                return None;
            }
            let ast::Expr::CallExpr(alloc) = local.initializer()? else {
                return None;
            };
            let fn_expr = alloc.expr()?;
            let ast::Expr::PathExpr(path) = fn_expr.clone() else {
                return None;
            };
            let name = path.path()?.segment()?.name_ref()?.text().to_string();
            let (item, capacity) = match name.as_str() {
                "with_capacity" => (StandardItem::VecCapacity, true),
                "new" => (StandardItem::VecNew, false),
                _ => return None,
            };
            site.standard(fn_expr.syntax().text_range(), item);
            if capacity {
                site.valid_vec_elements(receiver.syntax().text_range());
            }
        },
        ast::Stmt::ExprStmt(stmt) => {
            let ast::Expr::MethodCallExpr(reserve) = stmt.expr()? else {
                return None;
            };
            if reserve.name_ref()?.text() != "reserve" || reserve.arg_list()?.args().count() != 1 {
                return None;
            }
            let reserve_receiver = reserve.receiver()?;
            if crate::vector::simple_name(&reserve_receiver)?.text() != binding {
                return None;
            }
            site.standard(reserve.syntax().text_range(), StandardItem::VecReserve);
            site.valid_vec_elements(receiver.syntax().text_range());
        },
        ast::Stmt::Item(_) => return None,
    }
    Some(site)
}

#[cfg(test)]
#[path = "tests/uninit_vec.rs"]
mod tests;
