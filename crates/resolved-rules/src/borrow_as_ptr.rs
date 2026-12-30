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
pub fn explicit(node: &SyntaxNode) -> [Option<Site>; 2] {
    explicit_sites(node).unwrap_or([None, None])
}

fn explicit_sites(node: &SyntaxNode) -> Option<[Option<Site>; 2]> {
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
    let site = |report: &SyntaxNode| {
        Site::new(
            node,
            report,
            PointerCheck::WrittenReferenceCast,
            &LINT,
            "borrow as raw pointer",
        )
    };
    let mut outer = node.clone();
    let mut inside = None;
    for group in node
        .ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
    {
        inside = Some(outer);
        outer = group;
    }
    Some(match inside {
        Some(inner) => [
            site(&inner).with_minimum(node, (1, 82)),
            site(&outer).with_versions(node, (1, 51), (1, 82)),
        ],
        None => [site(node).with_minimum(node, (1, 51)), None],
    })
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
