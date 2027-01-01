//! Standard Option and slice iterator cloned calls whose referents implement Copy.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, ClonedCopyItem, Reason, Span};

use crate::{
    answer::node,
    iterator_maps::{self, Container},
};

fn option_referent_is_copy(db: &RootDatabase, receiver: &ra_ap_hir::Type<'_>) -> bool {
    receiver
        .type_arguments()
        .next()
        .and_then(|item| item.as_reference().map(|(referent, _)| referent))
        .is_some_and(|referent| referent.is_copy(db))
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if expression
        .name_ref()
        .is_none_or(|name| name.text() != "cloned")
        || expression
            .arg_list()
            .is_none_or(|arguments| arguments.args().next().is_some())
    {
        return Ok(Answer::ClonedCopyItem(None));
    }
    let owner = iterator_maps::method_owner(sema, &expression)?;
    let receiver = expression.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    let item = match owner {
        Some(Container::Iterator) => receiver_type
            .iterator_item(sema.db)
            .and_then(|item| item.as_reference().map(|(referent, _)| referent))
            .filter(|referent| referent.is_copy(sema.db))
            .map(|_| ClonedCopyItem::Iterator),
        Some(Container::Option) if option_referent_is_copy(sema.db, &receiver_type) => {
            Some(ClonedCopyItem::Option)
        },
        Some(Container::Option | Container::Result) | None => None,
    };
    Ok(Answer::ClonedCopyItem(item))
}
