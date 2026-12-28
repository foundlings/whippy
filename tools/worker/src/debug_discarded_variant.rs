use crate::extraction::{self, Container, Sema};
use ra_ap_hir::{LangItem, Trait};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

enum Projection {
    Ok,
    Err,
}

fn check(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<Projection> {
    let ast::Expr::MethodCallExpr(projection) = extraction::ungroup(call.receiver()?)? else {
        return None;
    };
    if extraction::container(sema, call) != Some(Container::Option)
        || extraction::container(sema, &projection) != Some(Container::Result)
    {
        return None;
    }
    let ty = sema.type_of_expr(&projection.receiver()?)?.original;
    if extraction::typed_container(sema, &ty)? != Container::Result {
        return None;
    }
    let mut arguments = ty.type_arguments();
    let value = arguments.next()?;
    let error = arguments.next()?;
    let name = projection.name_ref()?;
    let (discarded, projection) = match name.text() {
        "ok" => (error, Projection::Ok),
        "err" => (value, Projection::Err),
        _ => return None,
    };
    let scope = sema.scope(call.syntax())?;
    let debug = Trait::lang(sema.db, scope.krate(), LangItem::Debug)?;
    (!discarded.contains_unknown() && discarded.impls_trait(sema.db, debug, &[]))
        .then_some(projection)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    let holds = match check(sema, &call) {
        Some(Projection::Ok) => true,
        Some(Projection::Err) => crate::written_msrv::supports(call.syntax(), (1, 17, 0))?,
        None => false,
    };
    Ok(Answer::Holds(holds))
}
