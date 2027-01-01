use crate::{
    evaluation::Evaluation,
    pointer_site::{Site, is_written_place, ungroup},
};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ref_as_ptr",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct ReferenceCastEdit {
    pub cast: ra_ap_syntax::TextRange,
    pub edit: crate::SourceEdit,
}

#[must_use]
pub fn edit(node: &SyntaxNode) -> Option<ReferenceCastEdit> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let ast::Type::PtrType(target) = cast.ty()? else {
        return None;
    };
    let expression = cast.expr()?;
    let function = if target.mut_token().is_some() {
        "from_mut"
    } else {
        "from_ref"
    };
    let pointee = target.ty()?;
    let generic = if ast::InferType::can_cast(pointee.syntax().kind()) {
        String::new()
    } else {
        format!("::<{}>", pointee.syntax().text())
    };
    let replacement = format!(
        "std::ptr::{function}{generic}({})",
        expression.syntax().text()
    );
    let range = node.text_range();
    Some(ReferenceCastEdit {
        cast: range,
        edit: crate::SourceEdit { range, replacement },
    })
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let ast::Type::PtrType(target) = cast.ty()? else {
        return None;
    };
    // The written operand can itself be a reference value (a local, parameter,
    // or field projection), so syntax alone cannot require an explicit `&`.
    // The worker query below proves that it is a reference with this pointee.
    let (place, explicit) = match ungroup(cast.expr()?)? {
        ast::Expr::RefExpr(reference) if reference.raw_token().is_none() => {
            (is_written_place(ungroup(reference.expr()?)?), true)
        },
        value @ (ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_)) => {
            (is_written_place(value), false)
        },
        _ => return None,
    };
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
    let site = Site::new(
        node,
        grouped.as_ref().unwrap_or(node),
        PointerCheck::WrittenReferenceCast,
        &LINT,
        "reference as raw pointer",
    )
    .with_minimum(node, (1, 76))?;
    let site = if explicit && place && !matches!(target.ty(), Some(ast::Type::DynTraitType(_))) {
        site.with_competing_lint(&crate::borrow_as_ptr::LINT)
    } else {
        site
    };
    Some(site)
}
