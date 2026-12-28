use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::deref_addrof",
    groups: &["clippy::complexity", "clippy::all"],
    default: Level::Warn,
};

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr()?;
    }
    Some(expression)
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let deref = ast::PrefixExpr::cast(node.clone())?;
    if deref.op_kind()? != ast::UnaryOp::Deref {
        return None;
    }
    let ast::Expr::RefExpr(reference) = ungroup(deref.expr()?)? else {
        return None;
    };
    let referent = ungroup(reference.expr()?)?;
    // Arrays can be promoted by this expression. Field paths can cross unions.
    let mut place = referent;
    loop {
        match place {
            ast::Expr::ArrayExpr(_) | ast::Expr::FieldExpr(_) | ast::Expr::MacroExpr(_) => {
                return None;
            },
            ast::Expr::IndexExpr(index) => place = ungroup(index.base()?)?,
            _ => break,
        }
    }
    let expression = node
        .ancestors()
        .take_while(|parent| parent == node || ast::ParenExpr::can_cast(parent.kind()))
        .last()?;
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(&expression)?,
        message: "immediately dereferencing a reference",
    })
}

#[cfg(test)]
#[path = "tests/deref_addrof.rs"]
mod tests;
