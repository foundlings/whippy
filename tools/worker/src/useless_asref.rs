//! Semantic checks for redundant reference conversions.
use crate::{answer::node, definition, iterator_maps::Container};
use ra_ap_hir::{LangItem, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn reference_depth<'db>(mut ty: ra_ap_hir::Type<'db>) -> (ra_ap_hir::Type<'db>, usize) {
    let mut depth = 0_usize;
    while let Some((inner, _)) = ty.as_reference() {
        ty = inner;
        depth = depth.saturating_add(1);
    }
    (ty, depth)
}

fn type_of<'db>(sema: &Sema<'db>, expression: &ast::Expr) -> Result<ra_ap_hir::Type<'db>, Reason> {
    let ty = sema
        .type_of_expr(expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        Err(Reason::UnknownType)
    } else {
        Ok(ty)
    }
}

fn direct_parent_method(call: &ast::MethodCallExpr) -> Option<ast::MethodCallExpr> {
    let parent = call.syntax().parent()?;
    let method = ast::MethodCallExpr::cast(parent)?;
    let receiver = method.receiver()?;
    receiver
        .syntax()
        .text_range()
        .contains_range(call.syntax().text_range())
        .then_some(method)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let standard = definition::builtin_trait_method(sema.db, function, "convert::AsRef")
        || definition::builtin_trait_method(sema.db, function, "convert::AsMut");
    if !standard {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = type_of(sema, &receiver)?;
    let result_type = type_of(sema, &ast::Expr::MethodCallExpr(call.clone()))?;
    let (receiver_base, receiver_depth) = reference_depth(receiver_type);
    let (result_base, result_depth) = reference_depth(result_type);
    if receiver_base != result_base || receiver_depth < result_depth {
        return Ok(Answer::Holds(false));
    }
    if direct_parent_method(&call).is_some() {
        return Ok(Answer::Holds(false));
    }
    if ast::ClosureExpr::cast(call.syntax().parent().ok_or(Reason::NoNode)?).is_some()
        && receiver_depth != result_depth
    {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(true))
}

fn option_result_as_ref(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if call.name_ref().is_none_or(|name| name.text() != "as_ref") {
        return Ok(false);
    }
    let Some(Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    }) = definition::method(sema, call)
    else {
        return Ok(false);
    };
    Ok(name == "as_ref" && matches!(path.as_str(), "option::Option" | "result::Result"))
}

fn map_owner(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<Option<Container>, Reason> {
    crate::iterator_maps::method_owner(sema, call)
}

pub fn option_as_ref_clone(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if !option_result_as_ref(sema, &call)? {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = type_of(sema, &receiver)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let clone_trait = Trait::lang(
        sema.db,
        function.module(sema.db).krate(sema.db),
        LangItem::Clone,
    )
    .ok_or(Reason::Unresolved)?;
    if !receiver_type.impls_trait(sema.db, clone_trait, &[]) {
        return Ok(Answer::Holds(false));
    }
    let Some(map) = direct_parent_method(&call) else {
        return Ok(Answer::Holds(false));
    };
    if map.name_ref().is_none_or(|name| name.text() != "map") {
        return Ok(Answer::Holds(false));
    }
    let owner = map_owner(sema, &map)?;
    if !matches!(owner, Some(Container::Option | Container::Result)) {
        return Ok(Answer::Holds(false));
    }
    let map_clone = crate::map_cloning::of(
        sema,
        &map,
        owner,
        crate::map_cloning::AsRefMap::UselessAsRef,
    )?;
    let holds = match map_clone {
        Answer::Holds(holds) => holds,
        Answer::Spans(spans) => !spans.is_empty(),
        Answer::Type(_)
        | Answer::ClonedCopyItem(_)
        | Answer::DerefMethod(_)
        | Answer::UnwrapInResult(_)
        | Answer::TryErr(_)
        | Answer::AdtTypeParameterNames(_)
        | Answer::StringReference(_)
        | Answer::BorrowedComparison(_)
        | Answer::ForgottenValue(_)
        | Answer::RecordFields(_)
        | Answer::MissingTraitMethods(_)
        | Answer::FullDrain(_)
        | Answer::Definition(_)
        | Answer::ManualPopIf(_)
        | Answer::Constant(_)
        | Answer::UnsignedOperands(_)
        | Answer::Indexing(_)
        | Answer::Expansion(_)
        | Answer::MacroStability(_)
        | Answer::StableSince(_)
        | Answer::UndefinedLayout(_)
        | Answer::AnyBorrow(_)
        | Answer::Listed(_)
        | Answer::Wildcard(_)
        | Answer::CloneEffect(_)
        | Answer::Offsets(_)
        | Answer::Sizes(_)
        | Answer::EnumCast(_)
        | Answer::VolatileRecord(_)
        | Answer::DefaultMethod(_)
        | Answer::SliceBytes(_)
        | Answer::ProjectedBorrow(_)
        | Answer::WrappedPointer(_)
        | Answer::FloatClamp(_)
        | Answer::TraitMethodConflicts(_)
        | Answer::UnsafeOperations(_)
        | Answer::FloatPower(_)
        | Answer::DisplayReceiver(_)
        | Answer::DebugAssertionMutations(_)
        | Answer::IteratorArgument
        | Answer::ReceiverAdjustment(_)
        | Answer::SharedIf(_)
        | Answer::MapOr(_)
        | Answer::AsciiComparison(_)
        | Answer::AsciiReceiver(_)
        | Answer::BoundedRangeIndex { .. }
        | Answer::SliceDeref(_)
        | Answer::IndexRefutableSlice(_)
        | Answer::FloatComparison(_)
        | Answer::FloatConstValue(_)
        | Answer::MutexAtomicType(_)
        | Answer::Unavailable(_) => false,
    };
    Ok(Answer::Holds(holds))
}
