use ra_ap_syntax::ast::HasArgList;
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasName},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::replace_box",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let ast::Expr::BinExpr(assign) = ast::Expr::cast(node.clone())? else {
        return None;
    };
    if assign.op_kind()? != (ast::BinaryOp::Assignment { op: None }) {
        return None;
    }
    let lhs = assign.lhs()?;
    let direct_target = matches!(&lhs, ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_));
    let target_text = lhs.syntax().text().to_string();
    if !direct_target
        && !matches!(&lhs, ast::Expr::PrefixExpr(deref) if deref.op_kind()? == ast::UnaryOp::Deref)
    {
        return None;
    }
    let ast::Expr::CallExpr(new_box) = assign.rhs()? else {
        return None;
    };
    if new_box
        .arg_list()?
        .args()
        .next()
        .is_some_and(|argument| matches!(argument, ast::Expr::ArrayExpr(_)))
    {
        return None;
    }
    if direct_target
        && (has_consuming_neighbor(&assign, &target_text)
            || is_late_initialized(&assign, &target_text))
    {
        return None;
    }
    let ctor = new_box.expr()?;
    let ast::Expr::PathExpr(path) = ctor.clone() else {
        return None;
    };
    let written = path.path()?.segment()?.name_ref()?;
    let name = written.text();
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "replacing boxed content by allocating a new box",
    );
    site.sized_box(lhs.syntax().text_range());
    match name {
        "new" => site.standard(ctor.syntax().text_range(), StandardItem::BoxNew),
        "default" => site.standard(ctor.syntax().text_range(), StandardItem::DefaultMethod),
        _ => return None,
    }
    Some(site)
}

fn direct_statement_list(
    node: &ra_ap_syntax::SyntaxNode,
) -> Option<(ra_ap_syntax::SyntaxNode, ast::StmtList)> {
    let mut child = node.clone();
    let mut parent = child.parent()?;
    loop {
        if let Some(list) = ast::StmtList::cast(parent.clone()) {
            return Some((child, list));
        }
        child = parent.clone();
        parent = parent.parent()?;
    }
}

fn has_consuming_neighbor(assign: &ast::BinExpr, target: &str) -> bool {
    let Some((child, _)) = direct_statement_list(assign.syntax()) else {
        return false;
    };
    let root = target.split('.').next().unwrap_or(target);
    for statement in child
        .siblings(ra_ap_syntax::Direction::Prev)
        .skip(1)
        .filter_map(ast::Stmt::cast)
    {
        match statement {
            ast::Stmt::LetStmt(local) => {
                let Some(ast::Pat::IdentPat(binding)) = local.pat() else {
                    continue;
                };
                if binding.name().is_some_and(|name| name.text() == root) {
                    return false;
                }
                let binds_value = binding.ref_token().is_none();
                if binds_value
                    && local
                        .initializer()
                        .is_some_and(|value| value.syntax().text() == target)
                {
                    return true;
                }
            },
            ast::Stmt::ExprStmt(statement) => {
                let Some(ast::Expr::CallExpr(call)) = statement.expr() else {
                    continue;
                };
                let is_drop = call
                    .expr()
                    .is_some_and(|callee| callee.syntax().text() == "drop");
                if is_drop
                    && call
                        .arg_list()
                        .and_then(|arguments| arguments.args().next())
                        .is_some_and(|argument| argument.syntax().text() == target)
                {
                    return true;
                }
            },
            ast::Stmt::Item(_) => {},
        }
    }
    child
        .siblings(ra_ap_syntax::Direction::Next)
        .skip(1)
        .filter_map(ast::Stmt::cast)
        .any(|statement| match statement {
            ast::Stmt::ExprStmt(statement) => statement
                .expr()
                .is_some_and(|expr| expr.syntax().text() == target),
            ast::Stmt::Item(_) | ast::Stmt::LetStmt(_) => false,
        })
}

fn is_late_initialized(assign: &ast::BinExpr, target: &str) -> bool {
    let Some(ast::Expr::PathExpr(path)) = assign.lhs() else {
        return false;
    };
    let Some(name) = path
        .path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
    else {
        return false;
    };
    let Some((child, _)) = direct_statement_list(assign.syntax()) else {
        return false;
    };
    child
        .siblings(ra_ap_syntax::Direction::Prev)
        .skip(1)
        .filter_map(ast::Stmt::cast)
        .any(|statement| match statement {
            ast::Stmt::LetStmt(local) => {
                local.initializer().is_none()
                    && local
                        .pat()
                        .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone())?.name())
                        .is_some_and(|local_name| {
                            local_name.text() == name.text() && target == name.text()
                        })
            },
            ast::Stmt::Item(_) | ast::Stmt::ExprStmt(_) => false,
        })
}

#[cfg(test)]
#[path = "tests/replace_box.rs"]
mod tests;
