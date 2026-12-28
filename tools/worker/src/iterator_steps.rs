//! Resolve the standard iterator methods behind directly written calls.
use crate::{
    answer::node,
    definition::{builtin_path, builtin_trait_method},
};
use ra_ap_hir::{Function, ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Constant, IteratorCheck, Reason, Span};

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
        CollectionNth, FilterNext, Next, NthZero, SkipNext, SkipZero, StepByZero, UnboundedRange,
        WhileLet,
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
    };
    Ok(Answer::Holds(holds))
}
