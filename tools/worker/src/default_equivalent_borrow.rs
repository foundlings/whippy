//! Verify that a written empty borrow has the expected shared string or slice type.
use ra_ap_hir::Mutability;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::Sema;

pub(super) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let adjusted = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    if adjusted.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some((referent, Mutability::Shared)) = adjusted.as_reference() else {
        return Ok(Answer::Holds(false));
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other written expression shapes do not prove an empty borrowed default"
    )]
    let equivalent = match expression {
        ast::Expr::Literal(literal) => {
            let ast::LiteralKind::String(text) = literal.kind() else {
                return Ok(Answer::Holds(false));
            };
            referent.is_str()
                && text
                    .value()
                    .map_err(|_escape| Reason::InvalidLiteral)?
                    .is_empty()
        },
        ast::Expr::RefExpr(reference)
            if reference.mut_token().is_none() && reference.raw_token().is_none() =>
        {
            let Some(ast::Expr::ArrayExpr(array)) = reference.expr() else {
                return Ok(Answer::Holds(false));
            };
            let ast::ArrayExprKind::ElementList(mut items) = array.kind() else {
                return Ok(Answer::Holds(false));
            };
            referent.is_slice() && items.next().is_none()
        },
        _ => false,
    };
    Ok(Answer::Holds(equivalent))
}
