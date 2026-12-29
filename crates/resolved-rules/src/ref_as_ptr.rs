use crate::{
    evaluation::Evaluation,
    pointer_site::{Site, ungroup},
};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ref_as_ptr",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let cast = ast::CastExpr::cast(node.clone())?;
    if !matches!(cast.ty(), Some(ast::Type::PtrType(_))) {
        return None;
    }
    let ast::Expr::RefExpr(reference) = ungroup(cast.expr()?)? else {
        return None;
    };
    if reference.raw_token().is_some() {
        return None;
    }
    let operand = ungroup(reference.expr()?)?;
    let place = is_written_place(operand);
    let ends_at_argument = node
        .ancestors()
        .skip(1)
        .find(|parent| {
            !ast::ParenExpr::can_cast(parent.kind()) && !ast::CastExpr::can_cast(parent.kind())
        })
        .is_some_and(|parent| ast::ArgList::can_cast(parent.kind()));
    if !(place || ends_at_argument && Evaluation::of(node) == Evaluation::Runtime) {
        return None;
    }
    let grouped = node
        .ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last();
    Site::new(
        node,
        grouped.as_ref().unwrap_or(node),
        PointerCheck::WrittenReferenceCast,
        &LINT,
        "reference as raw pointer",
    )
    .with_minimum(node, (1, 76))
}

fn is_written_place(operand: ast::Expr) -> bool {
    match operand {
        ast::Expr::PathExpr(_) => true,
        ast::Expr::FieldExpr(field) => field.expr().and_then(ungroup).is_some_and(is_written_place),
        ast::Expr::IndexExpr(index) => index.base().and_then(ungroup).is_some_and(is_written_place),
        ast::Expr::PrefixExpr(prefix) => {
            prefix.op_kind() == Some(ast::UnaryOp::Deref)
                && prefix
                    .expr()
                    .and_then(ungroup)
                    .is_some_and(is_written_place)
        },
        _ => false,
    }
}
