//! Answers one question about a node of a parsed source.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, TextRange, ast};
use whippy_evidence::{
    Answer, Ask, CastModel, Expansion, ForwardingModel, Fact, Provenance, Reason, Span, Type, Want,
};

/// The innermost node of the wanted kind covering exactly this range.
pub fn node<N: AstNode>(source: &SourceFile, span: Span) -> Option<N> {
    let range = TextRange::new(span.start.into(), span.end.into());
    if !source.syntax().text_range().contains_range(range) {
        return None;
    }
    let start = match source.syntax().covering_element(range) {
        NodeOrToken::Node(node) => node,
        NodeOrToken::Token(token) => token.parent()?,
    };
    start
        .ancestors()
        .take_while(|node| node.text_range() == range)
        .find_map(N::cast)
}

fn definition(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let found = if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        crate::definition::method(sema, &call)
    } else if let Some(call) = node::<ast::CallExpr>(source, span) {
        crate::definition::call(sema, &call)
    } else if let Some(tree) = node::<ast::UseTree>(source, span) {
        crate::definition::import(sema, &tree)
    } else if let Some(path) = node::<ast::PathExpr>(source, span) {
        crate::epsilon::definition(sema, &path)
    } else {
        return Err(Reason::NoNode);
    };
    found.map(Answer::Definition).ok_or(Reason::Unresolved)
}

fn expression(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    adjusted: bool,
) -> Result<Answer, Reason> {
    let expr = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
    let ty = if adjusted {
        info.adjusted()
    } else {
        info.original
    };
    match crate::types::convert(sema.db, &ty, 4) {
        Type::Unknown => Err(Reason::UnknownType),
        known @ (Type::Integer(_)
        | Type::Float(_)
        | Type::Adt { .. }
        | Type::Reference(_)
        | Type::Never
        | Type::EmptyEnum
        | Type::Other) => Ok(Answer::Type(known)),
    }
}

pub fn answer(
    sema: &Semantics<'_, RootDatabase>,
    context: &crate::expansion::Context<'_>,
    source: &SourceFile,
    ask: Ask,
) -> Fact {
    let skipped = matches!(ask.want, Want::Definition | Want::Expansion)
        && node::<ast::MacroCall>(source, ask.span)
            .is_some_and(|call| crate::expansion::irrelevant(context, &call));
    let result = crate::trace::step(crate::trace::Step::Question(ask.want), || match ask.want {
        Want::Definition | Want::Expansion if skipped => Ok(Answer::Expansion(Expansion {
            pruned: true,
            ..Expansion::default()
        })),
        Want::Definition => match node::<ast::MacroCall>(source, ask.span) {
            Some(call) => crate::expansion::named(sema, &call, context.listed)
                .map(Answer::Definition)
                .ok_or(Reason::Unresolved),
            None => definition(sema, source, ask.span),
        },
        Want::Expansion => match node::<ast::MacroCall>(source, ask.span) {
            Some(call) => Ok(Answer::Expansion(crate::expansion::of(
                sema, context, &call,
            ))),
            None => node::<ast::Attr>(source, ask.span)
                .ok_or(Reason::NoNode)
                .and_then(|attr| crate::derives::resolve(sema, &attr, context.listed)),
        },
        Want::Type => expression(sema, source, ask.span, false),
        Want::Boolean => {
            let expr = node::<ast::Expr>(source, ask.span).ok_or(Reason::NoNode)?;
            let info = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
            Ok(Answer::Holds(info.original.is_bool()))
        },
        Want::Receiver => expression(sema, source, ask.span, true),
        Want::Listed => crate::resolved::listed(sema, source, ask.span, context.listed),
        Want::BuiltinTypePath => crate::written_types::builtin_adt(sema, source, ask.span),
        Want::BorrowedBoxTarget => crate::written_types::borrowed_payload(sema, source, ask.span),
        Want::WrittenTypeSmallerThan(bytes) => {
            crate::written_types::smaller_than(sema, source, ask.span, bytes)
        },
        Want::BoxDefault => crate::boxed_defaults::of(sema, source, ask.span),
        Want::MustUse => crate::resolved::must_use(sema, source, ask.span),
        Want::CopyClone => crate::copy_clone::of(sema, source, ask.span),
        Want::MethodForwardingClosure => crate::method_forwarding::of(sema, source, ask.span),
        Want::ForwardingClosure => {
            crate::forwarding::of(sema, source, ask.span, ForwardingModel::Conservative)
        },
        Want::ClippyForwardingClosure => {
            crate::forwarding::of(sema, source, ask.span, ForwardingModel::Clippy)
        },
        Want::NeedlessBorrow => crate::needless_borrow::of(sema, source, ask.span),
        Want::ImplicitClone => crate::implicit_clone::of(sema, source, ask.span),
        Want::DefaultTraitAccess => crate::default_trait_access::of(sema, source, ask.span),
        Want::BorrowDerefRef => crate::borrow_deref_ref::of(sema, source, ask.span),
        Want::ExplicitAutoDeref => crate::explicit_auto_deref::of(sema, source, ask.span),
        Want::UnnecessaryToOwned => crate::unnecessary_to_owned::of(sema, source, ask.span),
        Want::ClonedRefToSliceRefs => crate::cloned_ref_to_slice_refs::of(sema, source, ask.span),
        Want::AssertionDivisions => crate::assertion_division::of(sema, source, ask.span),
        Want::ClippyClosureOutputs => {
            crate::numeric_fallback::closure_outputs(sema, source, ask.span)
        },
        Want::NumericFallback => crate::numeric_fallback::of(sema, source, ask.span),
        Want::NeedlessQuestionMark => crate::needless_question_mark::of(sema, source, ask.span),
        Want::IgnoredErrors => crate::error_mapping::of(sema, source, ask.span),
        Want::MapFallback => crate::map_fallback::of(sema, source, ask.span),
        Want::LiteralExtraction => crate::literal_extraction::of(sema, source, ask.span),
        Want::PanickingExtraction => crate::panicking_extraction::of(sema, source, ask.span),
        Want::BuiltinOptionEnv => crate::builtin_option_env::of(sema, source, ask.span),
        Want::DebugDiscardedVariant => crate::debug_discarded_variant::of(sema, source, ask.span),
        Want::StandardDefaultFallback => crate::default_fallback::of(sema, source, ask.span),
        Want::IdentityConversion => crate::identity::of(sema, source, ask.span),
        Want::IteratorIdentity => crate::iterator_identity::of(sema, source, ask.span),
        Want::MustUseCandidate => crate::candidate::must_use_candidate(
            sema,
            source,
            ask.span,
            &mut context.exported.borrow_mut(),
        ),
        Want::PanicAny => crate::resolved::panic_any(sema, source, ask.span),
        Want::DropsCopy => crate::resolved::drops_copy(sema, source, ask.span),
        Want::VariantSizes => crate::variants::sizes(sema, source, ask.span),
        Want::Operator => {
            if let Some(binary) = node::<ast::BinExpr>(source, ask.span) {
                Ok(Answer::Holds(sema.resolve_bin_expr(&binary).is_some()))
            } else {
                let unary = node::<ast::PrefixExpr>(source, ask.span).ok_or(Reason::NoNode)?;
                Ok(Answer::Holds(sema.resolve_prefix_expr(&unary).is_some()))
            }
        },
        Want::SamePrimitiveOperands => crate::equal_operands::of(sema, source, ask.span),
        Want::LifetimeFreeTrait => crate::resolved::lifetime_free_trait(sema, source, ask.span),
        Want::CompleteUpdate => crate::record_update::of(sema, source, ask.span),
        Want::MissingFields => {
            let literal = node::<ast::RecordExpr>(source, ask.span).ok_or(Reason::NoNode)?;
            Ok(Answer::Holds(
                !sema.record_literal_missing_fields(&literal).is_empty(),
            ))
        },
        Want::Wildcard => crate::wildcard::of(sema, source, ask.span),
        Want::SameArms => crate::same_arms::of(sema, source, ask.span),
        Want::Parameter => crate::parameter::of(sema, source, ask.span),
        Want::ByValue => crate::consumption::needless(sema, source, ask.span),
        Want::EnumVariantCast => {
            crate::enum_cast::of(sema, source, ask.span, crate::enum_cast::Source::Variant)
        },
        Want::EnumValueCast => {
            crate::enum_cast::of(sema, source, ask.span, crate::enum_cast::Source::Value)
        },
        Want::CastSignLoss => crate::cast_sign::of(sema, source, ask.span, CastModel::Values),
        Want::ClippyCastSignLoss => crate::cast_sign::of(sema, source, ask.span, CastModel::Clippy),
        Want::DirectIntegerCastOperand => {
            crate::cast_operand::of(sema, source, ask.span, CastModel::Values)
        },
        Want::ClippyIntegerCastOperand => {
            crate::cast_operand::of(sema, source, ask.span, CastModel::Clippy)
        },
        Want::UnsignedOperands => crate::unsigned::of(sema, source, ask.span),
        Want::Indexing => crate::indexing::of(sema, source, ask.span),
        Want::UnitVariantPattern => crate::pattern_shape::unit_variant(sema, source, ask.span),
        Want::InfallibleTuplePattern => {
            crate::pattern_shape::infallible_tuple(sema, source, ask.span)
        },
        Want::IrrefutableBindingPattern => {
            crate::pattern_shape::single_binding(sema, source, ask.span)
        },
        Want::PatternInteger => {
            crate::constant::pattern(sema, source, ask.span).map(Answer::Constant)
        },
        Want::DirectConstant => node::<ast::Expr>(source, ask.span)
            .ok_or(Reason::NoNode)
            .and_then(|expr| crate::constant::direct(sema, &expr))
            .map(Answer::Constant),
        Want::Constant => node::<ast::Expr>(source, ask.span)
            .ok_or(Reason::NoNode)
            .and_then(|expr| crate::constant::of(sema, &expr))
            .map(Answer::Constant),
    });
    Fact {
        ask,
        provenance: Provenance::Source,
        answer: match result {
            Ok(answer) => answer,
            Err(reason) => Answer::Unavailable(reason),
        },
    }
}
