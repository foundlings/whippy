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

fn borrowed(node: &SyntaxNode) -> Option<ast::Expr> {
    let deref = ast::PrefixExpr::cast(node.clone())?;
    if deref.op_kind()? != ast::UnaryOp::Deref {
        return None;
    }
    let ast::Expr::RefExpr(reference) = ungroup(deref.expr()?)? else {
        return None;
    };
    ungroup(reference.expr()?)
}

#[must_use]
pub fn projected(node: &SyntaxNode) -> Option<ast::Expr> {
    let value = borrowed(node)?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other operands do not establish a removable borrow"
    )]
    match &value {
        ast::Expr::ArrayExpr(a) if matches!(a.kind(), ast::ArrayExprKind::Repeat { .. }) => {
            Some(value)
        },
        ast::Expr::FieldExpr(_) => Some(value),
        ast::Expr::IndexExpr(index) => {
            let mut base = ungroup(index.base()?)?;
            while let ast::Expr::IndexExpr(inner) = base {
                base = ungroup(inner.base()?)?;
            }
            matches!(base, ast::Expr::FieldExpr(_)).then_some(value)
        },
        _ => None,
    }
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let referent = borrowed(node)?;
    // Arrays can be promoted by this expression. Field paths can cross unions.
    let mut place = referent;
    while let ast::Expr::IndexExpr(index) = place {
        place = ungroup(index.base()?)?;
    }
    if matches!(
        place,
        ast::Expr::ArrayExpr(_) | ast::Expr::FieldExpr(_) | ast::Expr::MacroExpr(_)
    ) {
        return None;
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
