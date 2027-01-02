//! Resolve the standard iterator methods behind directly written calls.
use crate::{
    answer::node,
    definition::{builtin_path, builtin_trait_method},
};
use ra_ap_hir::{
    Access, Adjust, AsAssocItem, AssocItem, AssocItemContainer, AutoBorrow, Function, LangItem,
    ModuleDef, Mutability, ScopeDef, Semantics, Trait,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Constant, IteratorCheck, Reason, ReceiverAdjustment, Span};

pub type Sema<'a> = Semantics<'a, RootDatabase>;

const ITERATOR: &str = "iter::traits::iterator::Iterator";
const DOUBLE_ENDED: &str = "iter::traits::double_ended::DoubleEndedIterator";

pub fn ungroup(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

fn method(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<Function, Reason> {
    sema.resolve_method_call(call).ok_or(Reason::Unresolved)
}

pub fn is_iterator_method(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    Ok(builtin_trait_method(sema.db, method(sema, call)?, ITERATOR))
}

fn receiver_method(call: &ast::MethodCallExpr) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(receiver) = ungroup(call.receiver()?)? else {
        return None;
    };
    Some(receiver)
}

fn named(call: &ast::MethodCallExpr, name: &str) -> bool {
    call.name_ref()
        .is_some_and(|written| written.text() == name)
}

fn collection_nth(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let Some(iter) = receiver_method(call) else {
        return Ok(false);
    };
    if !named(&iter, "iter") && !named(&iter, "iter_mut") {
        return Ok(false);
    }
    let function = method(sema, &iter)?;
    if !function.module(sema.db).krate(sema.db).is_builtin(sema.db) {
        return Ok(false);
    }
    let receiver = iter.receiver().ok_or(Reason::NoNode)?;
    let types = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    let built_in_collection = types
        .original
        .strip_references()
        .as_adt()
        .and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt)))
        .is_some_and(|path| {
            matches!(
                path.as_str(),
                "vec::Vec" | "collections::vec_deque::VecDeque"
            )
        });
    Ok(built_in_collection || types.adjusted().strip_references().is_slice())
}

#[derive(Clone, Copy)]
enum ZeroSource {
    Expression,
    NamedConstant,
}

fn zero(sema: &Sema<'_>, call: &ast::MethodCallExpr, source: ZeroSource) -> Result<bool, Reason> {
    let argument = call
        .arg_list()
        .and_then(|args| args.args().next())
        .ok_or(Reason::NoNode)?;
    if matches!(source, ZeroSource::Expression)
        && argument
            .syntax()
            .descendants()
            .any(|node| ast::PathExpr::can_cast(node.kind()))
    {
        return Ok(false);
    }
    Ok(crate::constant::direct(sema, &argument)? == Constant::Integer(0))
}

fn nth_zero(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let Some(function) = call.syntax().ancestors().find_map(ast::Fn::cast) else {
        return Ok(false);
    };
    let associated = function
        .syntax()
        .parent()
        .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()));
    let special_chain = receiver_method(call)
        .is_some_and(|inner| named(&inner, "bytes") || named(&inner, "cloned"));
    Ok(!associated
        && !special_chain
        && zero(sema, call, ZeroSource::Expression)?
        && !collection_nth(sema, call)?)
}

fn filter_next(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let reverse = named(call, "next_back");
    if reverse && !crate::written_msrv::supports(call.syntax(), (1, 27, 0))? {
        return Ok(false);
    }
    let need = if reverse { DOUBLE_ENDED } else { ITERATOR };
    if !builtin_trait_method(sema.db, method(sema, call)?, need) {
        return Ok(false);
    }
    let filter = receiver_method(call).ok_or(Reason::NoNode)?;
    is_iterator_method(sema, &filter)
}

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    check: IteratorCheck,
) -> Result<Answer, Reason> {
    use IteratorCheck::{
        ByRefPeekablePeek, CollectionNth, DoubleEndedLast, FilterNext, Next, NthZero,
        ExplicitIterLoop, RedundantClonedCallback, RedundantClonedItems, ReverseNext, SkipNext,
        SkipWhileNext, SkipZero, SliceIteratorNext, StepByZero, UnboundedRange, WhileLet,
        WhileLetEdit,
    };
    let call = || node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode);
    let standard = |verify: fn(&Sema<'_>, &ast::MethodCallExpr) -> Result<bool, Reason>| {
        let call = call()?;
        if is_iterator_method(sema, &call)? {
            verify(sema, &call)
        } else {
            Ok(false)
        }
    };
    let holds = match check {
        Next => is_iterator_method(sema, &call()?)?,
        SkipZero => standard(|sema, call| zero(sema, call, ZeroSource::Expression))?,
        StepByZero => standard(|sema, call| zero(sema, call, ZeroSource::NamedConstant))?,
        NthZero => standard(nth_zero)?,
        SkipNext => standard(|sema, call| {
            let skip = receiver_method(call).ok_or(Reason::NoNode)?;
            is_iterator_method(sema, &skip)
        })?,
        CollectionNth => standard(collection_nth)?,
        FilterNext => filter_next(sema, &call()?)?,
        UnboundedRange => crate::for_unbounded_range::of(sema, source, span)?,
        WhileLet => crate::while_let_on_iterator::of(sema, source, span)?,
        WhileLetEdit => crate::while_let_on_iterator::edit_supported(sema, source, span)?,
        RedundantClonedItems => redundant_cloned_items(sema, &call()?)?,
        RedundantClonedCallback => redundant_cloned_callback(sema, &call()?)?,
        SliceIteratorNext => slice_iterator_next(sema, &call()?)?,
        ReverseNext => reverse_next(sema, &call()?)?,
        DoubleEndedLast => double_ended_last(sema, &call()?)?,
        ByRefPeekablePeek => by_ref_peekable_peek(sema, &call()?)?,
        SkipWhileNext => skip_while_next(sema, &call()?)?,
        ExplicitIterLoop { allow_long_arrays } => {
            if let Some(adjustment) = local_explicit_iter_adjustment(sema, source, span)? {
                return Ok(Answer::ReceiverAdjustment(Some(adjustment)));
            }
            explicit_iter_loop(sema, source, span, allow_long_arrays)?
        },
        IteratorCheck::ExplicitIntoIterLoop => {
            return explicit_into_iter_loop(sema, source, span);
        },
    };
    Ok(Answer::Holds(holds))
}

/// Prove a custom `iter` method returns the associated iterator for a borrowed receiver.
#[path = "block_iteration.rs"]
mod block_iteration;

fn local_explicit_iter_adjustment(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Option<ReceiverAdjustment>, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(name) = call.name_ref() else {
        return Ok(None);
    };
    if !matches!(name.text(), "iter" | "iter_mut")
        || !call
            .arg_list()
            .is_some_and(|args| args.args().next().is_none())
    {
        return Ok(None);
    }
    let Some(loop_expression) = call.syntax().ancestors().find_map(ast::ForExpr::cast) else {
        return Ok(None);
    };
    if loop_expression
        .iterable()
        .and_then(ungroup)
        .is_none_or(|written| written.syntax() != call.syntax())
    {
        return Ok(None);
    }
    let Some(function) = sema.resolve_method_call(&call) else {
        return Ok(None);
    };
    let Some(AssocItemContainer::Impl(owner)) = function
        .as_assoc_item(sema.db)
        .map(|item| item.container(sema.db))
    else {
        return Ok(None);
    };
    if owner.trait_(sema.db).is_some()
        || owner
            .self_ty(sema.db)
            .as_adt()
            .is_none_or(|adt| adt.module(sema.db).krate(sema.db).is_builtin(sema.db))
    {
        return Ok(None);
    }
    let Some(self_param) = function.self_param(sema.db) else {
        return Ok(None);
    };
    let wanted = match self_param.access(sema.db) {
        Access::Shared => Mutability::Shared,
        Access::Exclusive => Mutability::Mut,
        Access::Owned => return Ok(None),
    };
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if receiver_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let krate = owner
        .self_ty(sema.db)
        .as_adt()
        .ok_or(Reason::Unresolved)?
        .module(sema.db)
        .krate(sema.db);
    let into_iterator =
        Trait::lang(sema.db, krate, LangItem::IntoIterator).ok_or(Reason::Unresolved)?;
    let into_iter = into_iterator
        .items(sema.db)
        .into_iter()
        .find_map(|item| match item {
            AssocItem::TypeAlias(alias) if alias.name(sema.db).as_str() == "IntoIter" => {
                Some(alias)
            },
            AssocItem::Function(_) | AssocItem::Const(_) | AssocItem::TypeAlias(_) => None,
        })
        .ok_or(Reason::Unresolved)?;
    let base = receiver_type.strip_references();
    if base.as_adt() != owner.self_ty(sema.db).as_adt()
        || receiver_type
            .as_reference()
            .is_some_and(|(inner, mutability)| {
                inner.as_reference().is_some() || mutability == Mutability::Mut
            })
    {
        return Ok(None);
    }
    let borrowed = base.add_reference(sema.db, wanted);
    let matches = if let Some(ra_ap_hir::Adt::Struct(structure)) = base.as_adt()
        && let Some(declared) = sema.source(structure)
        && declared
            .value
            .syntax()
            .parent()
            .is_some_and(|node| ast::StmtList::can_cast(node.kind()))
    {
        block_iteration::matches(sema, structure, function, into_iterator, wanted)?
    } else {
        if !borrowed.impls_trait(sema.db, into_iterator, &[]) {
            return Ok(None);
        }
        let projected = borrowed
            .normalize_trait_assoc_type(sema.db, &[], into_iter)
            .ok_or(Reason::Unresolved)?;
        let returned = sema
            .type_of_expr(&ast::Expr::MethodCallExpr(call))
            .ok_or(Reason::UnknownType)?
            .original;
        if returned.contains_unknown() || projected.contains_unknown() {
            return Err(Reason::UnknownType);
        }
        projected == returned
    };
    if !matches {
        return Ok(None);
    }
    let adjustment = match (receiver_type.as_reference(), wanted) {
        (Some((_, Mutability::Shared)), Mutability::Shared) => ReceiverAdjustment::None,
        (Some((_, Mutability::Mut)), Mutability::Shared) => ReceiverAdjustment::Reborrow,
        (Some((_, Mutability::Shared)), Mutability::Mut) => return Ok(None),
        (Some((_, Mutability::Mut)), Mutability::Mut) => ReceiverAdjustment::ReborrowMut,
        (None, Mutability::Shared) => ReceiverAdjustment::Borrow,
        (None, Mutability::Mut) => ReceiverAdjustment::BorrowMut,
    };
    Ok(Some(adjustment))
}

fn explicit_into_iter_loop(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if !named(&call, "into_iter")
        || !call
            .arg_list()
            .is_some_and(|arguments| arguments.args().next().is_none())
        || call
            .syntax()
            .ancestors()
            .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
    {
        return Ok(Answer::ReceiverAdjustment(None));
    }
    let Some(loop_expression) = call.syntax().ancestors().find_map(ast::ForExpr::cast) else {
        return Ok(Answer::ReceiverAdjustment(None));
    };
    if loop_expression
        .iterable()
        .and_then(ungroup)
        .is_none_or(|written| written.syntax() != call.syntax())
    {
        return Ok(Answer::ReceiverAdjustment(None));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let Some(function) = sema.resolve_method_call(&call) else {
        return crate::into_iter_adjustment::local(sema, &receiver, &call)
            .map(|adjustment| Answer::ReceiverAdjustment(Some(adjustment)));
    };
    if !builtin_trait_method(sema.db, function, "iter::traits::collect::IntoIterator") {
        return Ok(Answer::ReceiverAdjustment(None));
    }
    let Some(adjustments) = sema.expr_adjustments(&receiver) else {
        let types = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
        if types.original.contains_unknown()
            || types.original.as_reference().is_some()
            || types.has_adjustment()
        {
            return Err(Reason::UnknownType);
        }
        return Ok(Answer::ReceiverAdjustment(Some(ReceiverAdjustment::None)));
    };
    let adjustment = match adjustments.as_slice() {
        [] => ReceiverAdjustment::None,
        [step] => match step.kind {
            Adjust::Borrow(AutoBorrow::Ref(Mutability::Mut)) => ReceiverAdjustment::BorrowMut,
            Adjust::Borrow(AutoBorrow::Ref(Mutability::Shared)) => ReceiverAdjustment::Borrow,
            _ => return Ok(Answer::ReceiverAdjustment(None)),
        },
        [deref, borrow] if deref.kind == Adjust::Deref(None) => match borrow.kind {
            Adjust::Borrow(AutoBorrow::Ref(Mutability::Mut)) => ReceiverAdjustment::ReborrowMut,
            Adjust::Borrow(AutoBorrow::Ref(Mutability::Shared))
                if deref.source == borrow.target =>
            {
                ReceiverAdjustment::None
            },
            Adjust::Borrow(AutoBorrow::Ref(Mutability::Shared)) => ReceiverAdjustment::Reborrow,
            _ => return Ok(Answer::ReceiverAdjustment(None)),
        },
        _ => return Ok(Answer::ReceiverAdjustment(None)),
    };
    Ok(Answer::ReceiverAdjustment(Some(adjustment)))
}

fn explicit_iter_loop(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    allow_long_arrays: bool,
) -> Result<bool, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(name) = call.name_ref() else {
        return Ok(false);
    };
    if !matches!(name.text(), "iter" | "iter_mut")
        || !call
            .arg_list()
            .is_some_and(|arguments| arguments.args().next().is_none())
    {
        return Ok(false);
    }
    let Some(loop_expression) = call.syntax().ancestors().find_map(ast::ForExpr::cast) else {
        return Ok(false);
    };
    let Some(iterable) = loop_expression.iterable() else {
        return Ok(false);
    };
    if ungroup(iterable).is_none_or(|written| written.syntax() != call.syntax()) {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    if matches!(ungroup(receiver.clone()), Some(ast::Expr::MacroExpr(_))) {
        return Ok(false);
    }
    let Some(function) = sema.resolve_method_call(&call) else {
        return Ok(false);
    };
    if !function.module(sema.db).krate(sema.db).is_builtin(sema.db)
        || function.name(sema.db).as_str() != name.text()
    {
        return Ok(false);
    }
    let Some(assoc) = function.as_assoc_item(sema.db) else {
        return Ok(false);
    };
    let AssocItemContainer::Impl(owner) = assoc.container(sema.db) else {
        return Ok(false);
    };
    if owner.trait_(sema.db).is_some() {
        return Ok(false);
    }
    let original = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    if original
        .original
        .as_reference()
        .is_some_and(|(_, mutability)| mutability == Mutability::Mut)
    {
        // The pinned default does not reborrow a mutable reference for this lint.
        return Ok(false);
    }
    let receiver_type = original.original.strip_references();
    let Some(receiver_adt) = receiver_type.as_adt() else {
        if receiver_type.is_slice() && owner.self_ty(sema.db).is_slice() {
            return Ok(true);
        }
        if !receiver_type.is_array() || !owner.self_ty(sema.db).is_slice() {
            return Ok(false);
        }
        return Ok(allow_long_arrays
            || receiver_type
                .as_array(sema.db)
                .is_some_and(|(_, length)| length <= 32));
    };
    let Some(path) = builtin_path(sema.db, ModuleDef::Adt(receiver_adt)) else {
        return Ok(false);
    };
    let allowed = matches!(
        path.as_str(),
        "vec::Vec"
            | "collections::linked_list::LinkedList"
            | "collections::vec_deque::VecDeque"
            | "collections::binary_heap::BinaryHeap"
            | "collections::hash::map::HashMap"
            | "collections::btree::map::BTreeMap"
            | "collections::hash::set::HashSet"
            | "collections::btree::set::BTreeSet"
    );
    if !allowed {
        return Ok(false);
    }
    let owner_path = owner
        .self_ty(sema.db)
        .as_adt()
        .and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt)));
    let supported_owner =
        owner.self_ty(sema.db).is_slice() || owner_path.as_deref() == Some(path.as_str());
    if !supported_owner {
        return Ok(false);
    }
    Ok(true)
}

fn redundant_cloned_items(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let Some(cloned) = receiver_method(call) else {
        return Ok(false);
    };
    Ok(named(call, "count")
        && is_iterator_method(sema, call)?
        && named(&cloned, "cloned")
        && is_iterator_method(sema, &cloned)?)
}

fn redundant_cloned_callback(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if !call
        .name_ref()
        .is_some_and(|name| matches!(name.text(), "map" | "for_each" | "all" | "any"))
    {
        return Ok(false);
    }
    let Some(cloned) = receiver_method(call) else {
        return Ok(false);
    };
    if !named(&cloned, "cloned")
        || !cloned
            .arg_list()
            .is_some_and(|arguments| arguments.args().next().is_none())
        || !is_iterator_method(sema, call)?
        || !is_iterator_method(sema, &cloned)?
    {
        return Ok(false);
    }
    let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
    let Some(ast::Expr::ClosureExpr(closure)) = arguments.next() else {
        return Ok(false);
    };
    if arguments.next().is_some() {
        return Ok(false);
    }
    let mut parameters = closure.param_list().ok_or(Reason::NoNode)?.params();
    let Some(parameter) = parameters.next() else {
        return Ok(false);
    };
    if parameters.next().is_some() {
        return Ok(false);
    }
    let Some(ast::Pat::IdentPat(binding)) = parameter.pat() else {
        return Ok(false);
    };
    if binding.pat().is_some() || binding.ref_token().is_some() {
        return Ok(false);
    }
    if binding.mut_token().is_some() || parameter.ty().is_some() {
        return Ok(false);
    }
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let ty = local.ty(sema.db);
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !ty.as_adt().is_some_and(|adt| {
        builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() == Some("string::String")
    }) {
        return Ok(false);
    }
    let body = closure.body().ok_or(Reason::NoNode)?;
    crate::consumption::callback_reads(sema, &binding, local, &body)
}

fn slice_iterator_next(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if !named(call, "next") || !is_iterator_method(sema, call)? {
        return Ok(false);
    }
    let Some(iter) = receiver_method(call) else {
        return Ok(false);
    };
    if !named(&iter, "iter") && !named(&iter, "iter_mut") {
        return Ok(false);
    }
    if !method(sema, &iter)?
        .module(sema.db)
        .krate(sema.db)
        .is_builtin(sema.db)
    {
        return Ok(false);
    }
    let receiver = iter.receiver().ok_or(Reason::NoNode)?;
    slice_like(sema, &receiver)
}

fn reverse_next(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if !named(call, "next") || !is_iterator_method(sema, call)? {
        return Ok(false);
    }
    let Some(rev) = receiver_method(call) else {
        return Ok(false);
    };
    Ok(named(&rev, "rev") && is_iterator_method(sema, &rev)?)
}

fn double_ended_last(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if !named(call, "last") {
        return Ok(false);
    }
    let function = method(sema, call)?;
    let Some(item) = function.as_assoc_item(sema.db) else {
        return Ok(false);
    };
    let AssocItemContainer::Trait(iterator) = item.container(sema.db) else {
        return Ok(false);
    };
    if function.name(sema.db).as_str() != "last"
        || builtin_path(sema.db, ModuleDef::Trait(iterator)).as_deref() != Some(ITERATOR)
    {
        return Ok(false);
    }
    let double_ended = double_ended_trait(sema, iterator)?;
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if receiver_type.is_mutable_reference() || receiver_type.is_raw_ptr() {
        return Ok(false);
    }
    let receiver_type = receiver_type.strip_references();
    Ok(receiver_type.impls_trait(sema.db, double_ended, &[]))
}

fn double_ended_trait(sema: &Sema<'_>, iterator: Trait) -> Result<Trait, Reason> {
    let module = iterator
        .module(sema.db)
        .parent(sema.db)
        .ok_or(Reason::Unresolved)?;
    let Some((_, ScopeDef::ModuleDef(ModuleDef::Module(module)))) = module
        .scope(sema.db, None)
        .into_iter()
        .find(|(name, _)| name.as_str() == "double_ended")
    else {
        return Err(Reason::Unresolved);
    };
    let Some((_, ScopeDef::ModuleDef(ModuleDef::Trait(trait_)))) = module
        .scope(sema.db, None)
        .into_iter()
        .find(|(name, _)| name.as_str() == "DoubleEndedIterator")
    else {
        return Err(Reason::Unresolved);
    };
    if builtin_path(sema.db, ModuleDef::Trait(trait_)).as_deref() != Some(DOUBLE_ENDED) {
        return Err(Reason::Unresolved);
    }
    Ok(trait_)
}

fn by_ref_peekable_peek(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if !named(call, "peek") {
        return Ok(false);
    }
    let Some(peekable) = receiver_method(call) else {
        return Ok(false);
    };
    if !named(&peekable, "peekable") || !is_iterator_method(sema, &peekable)? {
        return Ok(false);
    }
    let Some(by_ref) = receiver_method(&peekable) else {
        return Ok(false);
    };
    Ok(named(&by_ref, "by_ref") && is_iterator_method(sema, &by_ref)?)
}

fn skip_while_next(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if !named(call, "next") || !is_iterator_method(sema, call)? {
        return Ok(false);
    }
    let Some(skip) = receiver_method(call) else {
        return Ok(false);
    };
    Ok(named(&skip, "skip_while") && is_iterator_method(sema, &skip)?)
}

fn slice_like(sema: &Sema<'_>, expression: &ast::Expr) -> Result<bool, Reason> {
    let info = sema.type_of_expr(expression).ok_or(Reason::UnknownType)?;
    let ty = info.original.strip_references();
    Ok(
        (ty.is_slice() && matches!(expression, ast::Expr::IndexExpr(_)))
            || ty.is_array()
            || ty
                .as_adt()
                .and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt)))
                .is_some_and(|path| path == "vec::Vec"),
    )
}
