use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, HasAttrs, HasName},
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
        || allowed_on_enclosing_block(set_len.syntax())
    {
        return None;
    }
    let receiver = set_len.receiver()?;
    let place = receiver.syntax().text().to_string();
    let previous = previous_statement(&set_len)?;
    let mut site = Site::new(
        &LINT,
        previous.syntax().text_range(),
        "setting vector length immediately after allocation",
    );
    site.standard(set_len.syntax().text_range(), StandardItem::VecSetLen);
    match previous {
        ast::Stmt::LetStmt(local) => {
            let ast::Pat::IdentPat(pat) = local.pat()? else {
                return None;
            };
            if pat.name()?.text() != place {
                return None;
            }
            let ast::Expr::CallExpr(alloc) = local.initializer()? else {
                return None;
            };
            add_vec_constructor(&mut site, &alloc)?;
            site.valid_vec_elements(receiver.syntax().text_range());
        },
        ast::Stmt::ExprStmt(stmt) => {
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "Only direct reserve calls or reassignment can establish capacity here"
            )]
            match stmt.expr()? {
                ast::Expr::MethodCallExpr(reserve)
                    if reserve.name_ref()?.text() == "reserve"
                        && reserve.arg_list()?.args().count() == 1
                        && reserve.receiver()?.syntax().text() == place.as_str() =>
                {
                    site.standard(reserve.syntax().text_range(), StandardItem::VecReserve);
                },
                ast::Expr::BinExpr(assignment)
                    if assignment.op_kind()? == (ast::BinaryOp::Assignment { op: None })
                        && assignment.lhs()?.syntax().text() == place.as_str() =>
                {
                    let ast::Expr::CallExpr(alloc) = assignment.rhs()? else {
                        return None;
                    };
                    add_vec_constructor(&mut site, &alloc)?;
                },
                _ => return None,
            }
            site.valid_vec_elements(receiver.syntax().text_range());
        },
        ast::Stmt::Item(_) => return None,
    }
    Some(site)
}

fn allowed_on_enclosing_block(node: &ra_ap_syntax::SyntaxNode) -> bool {
    node.ancestors()
        .filter_map(ast::BlockExpr::cast)
        .any(|block| {
            block.attrs().any(|attribute| {
                attribute
                    .syntax()
                    .text()
                    .to_string()
                    .contains("allow(clippy::uninit_vec)")
            })
        })
}

fn add_vec_constructor(site: &mut Site, call: &ast::CallExpr) -> Option<()> {
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    let name_token = path.path()?.segment()?.name_ref()?;
    let name = name_token.text();
    let item = match name {
        "with_capacity" => StandardItem::VecCapacity,
        "new" => StandardItem::VecNew,
        "default" => StandardItem::DefaultMethod,
        _ => return None,
    };
    site.standard(path.syntax().text_range(), item);
    Some(())
}

fn previous_statement(set_len: &ast::MethodCallExpr) -> Option<ast::Stmt> {
    let mut child = set_len.syntax().clone();
    let mut parent = child.parent()?;
    loop {
        if ast::StmtList::can_cast(parent.kind())
            && let Some(previous) = child
                .siblings(ra_ap_syntax::Direction::Prev)
                .skip(1)
                .find_map(ast::Stmt::cast)
        {
            return Some(previous);
        }
        child = parent.clone();
        parent = parent.parent()?;
    }
}

#[cfg(test)]
#[path = "tests/uninit_vec.rs"]
mod tests;
