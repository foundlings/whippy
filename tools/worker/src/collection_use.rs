use ra_ap_hir::{AsAssocItem, AssocItemContainer, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{ast, SourceFile};
use whippy_evidence::{collection_use::CollectionUse, Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn standard(sema: &Sema<'_>, ty: &Type<'_>, paths: &[&str]) -> bool {
    ty.as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, adt.into()))
        .is_some_and(|path| paths.contains(&path.as_str()))
}

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    kind: CollectionUse,
) -> Result<Answer, Reason> {
    let matches = match kind {
        CollectionUse::EmptyArrayComparison => {
            let ty = receiver_type(sema, source, span)?;
            ty.is_slice() || ty.is_array() || standard(sema, &ty, &["vec::Vec"])
        },
        CollectionUse::EmptyStringComparison => {
            let ty = receiver_type(sema, source, span)?;
            ty.is_str() || standard(sema, &ty, &["string::String"])
        },
        CollectionUse::Length
        | CollectionUse::SliceOrDequeGet
        | CollectionUse::SliceFirst
        | CollectionUse::MapOrSetGet => {
            let call =
                crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
            method_matches(sema, &call, kind)?
        },
    };
    Ok(Answer::Holds(matches))
}

fn receiver_type<'db>(
    sema: &Sema<'db>,
    source: &SourceFile,
    span: Span,
) -> Result<Type<'db>, Reason> {
    let expr = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    Ok(sema
        .type_of_expr(&expr)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references())
}

fn method_matches(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    kind: CollectionUse,
) -> Result<bool, Reason> {
    let Some(method) = sema.resolve_method_call(call) else {
        return Ok(false);
    };
    if !method.module(sema.db).krate(sema.db).is_builtin(sema.db) {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    let adjusted = info
        .adjusted
        .as_ref()
        .unwrap_or(&info.original)
        .strip_references();
    let original = info.original;
    let peeled = original.strip_references();
    let inherent_slice = || {
        method.as_assoc_item(sema.db).is_some_and(|item| {
        matches!(item.container(sema.db), AssocItemContainer::Impl(implementation)
            if implementation.trait_(sema.db).is_none() && implementation.self_ty(sema.db).is_slice())
    })
    };
    Ok(match kind {
        CollectionUse::Length => {
            peeled.is_slice()
                || peeled.is_array()
                || peeled.is_str()
                || standard(
                    sema,
                    &peeled,
                    &[
                        "string::String",
                        "vec::Vec",
                        "collections::vec_deque::VecDeque",
                        "collections::binary_heap::BinaryHeap",
                        "collections::linked_list::LinkedList",
                        "collections::btree::map::BTreeMap",
                        "collections::btree::set::BTreeSet",
                        "collections::hash::map::HashMap",
                        "collections::hash::set::HashSet",
                        "ops::range::Range",
                        "ops::range::RangeInclusive",
                        "ffi::os_str::OsStr",
                        "ffi::os_str::OsString",
                    ],
                )
        },
        CollectionUse::SliceOrDequeGet => {
            inherent_slice() || standard(sema, &adjusted, &["collections::vec_deque::VecDeque"])
        },
        CollectionUse::SliceFirst => {
            inherent_slice()
                && (peeled.is_slice()
                    || peeled.is_array()
                    || standard(sema, &peeled, &["vec::Vec"]))
        },
        CollectionUse::MapOrSetGet => standard(
            sema,
            &original,
            &[
                "collections::btree::map::BTreeMap",
                "collections::btree::set::BTreeSet",
                "collections::hash::map::HashMap",
                "collections::hash::set::HashSet",
            ],
        ),
        CollectionUse::EmptyArrayComparison | CollectionUse::EmptyStringComparison => false,
    })
}

pub fn ord(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    Ok(Answer::Holds(sema.resolve_method_call(&call).is_some_and(
        |method| crate::definition::builtin_trait_method(sema.db, method, "cmp::Ord"),
    )))
}

pub fn partial_eq(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    Ok(Answer::Holds(sema.resolve_method_call(&call).is_some_and(
        |method| crate::definition::builtin_trait_method(sema.db, method, "cmp::PartialEq"),
    )))
}
