use crate::pointer_site::{Site, is_written_place, ungroup};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::borrow_as_ptr",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn explicit(node: &SyntaxNode) -> Option<Site> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let ast::Type::PtrType(target) = cast.ty()? else {
        return None;
    };
    if matches!(target.ty(), Some(ast::Type::DynTraitType(_))) {
        return None;
    }
    let ast::Expr::RefExpr(reference) = ungroup(cast.expr()?)? else {
        return None;
    };
    if !borrowed_place(&reference) {
        return None;
    }
    Site::new(
        node,
        node,
        PointerCheck::WrittenReferenceCast,
        &LINT,
        "borrow as raw pointer",
    )
    .with_minimum(node, (1, 51))
}

#[must_use]
pub fn implicit(node: &SyntaxNode) -> Option<Site> {
    let reference = ast::RefExpr::cast(node.clone())?;
    if !borrowed_place(&reference) {
        return None;
    }
    Site::new(
        node,
        node,
        PointerCheck::ImplicitRawBorrow,
        &LINT,
        "implicit borrow as raw pointer",
    )
    .with_minimum(node, (1, 82))
}

fn borrowed_place(reference: &ast::RefExpr) -> bool {
    reference.raw_token().is_none()
        && reference
            .expr()
            .and_then(ungroup)
            .is_some_and(is_written_place)
}
