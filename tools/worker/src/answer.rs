//! Answers one question about a node of a parsed source.
use ra_ap_hir::Semantics;
use ra_ap_hir::{ModuleDef, PathResolution};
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

fn create_dir(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let path = call
        .expr()
        .and_then(|expr| ast::PathExpr::cast(expr.syntax().clone()))
        .and_then(|expr| expr.path())
        .ok_or(Reason::NoNode)?;
    let is_create_dir = matches!(
        sema.resolve_path(&path),
        Some(PathResolution::Def(ModuleDef::Function(function)))
            if crate::definition::builtin_path(sema.db, ModuleDef::Function(function)).as_deref()
                == Some("fs::create_dir")
    );
    Ok(Answer::Holds(is_create_dir))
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
    listed: &crate::listed::Listed,
) -> Result<Answer, Reason> {
    let Some(expr) = node::<ast::Expr>(source, span)
        .or_else(|| crate::macro_operand::assertion_expression(sema, source, span))
    else {
        return crate::macro_operand::before_local_assertion(sema, source, span)
            .ok_or(Reason::NoNode);
    };
    // Inference can expand a later macro_rules declaration too early.
    // Only the actual prelude panic macro guarantees a never result here.
    if !adjusted
        && let ast::Expr::MacroExpr(invocation) = &expr
        && let Some(call) = invocation.macro_call()
        && let Some(written) = crate::macro_scope::written_macro(sema, &call)
        && written.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && matches!(
            written.name(sema.db).as_str(),
            "panic" | "panic_2015" | "panic_2021"
        )
        && sema.resolve_macro_call(&call) != Some(written)
    {
        return Ok(Answer::Type(Type::Never));
    }
    let info = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
    let ty = if adjusted {
        info.adjusted()
    } else {
        info.original
    };
    match crate::types::convert_with_listed(sema.db, &ty, 4, Some(listed)) {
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
        && node::<ast::MacroCall>(source, ask.span).is_some_and(|call| {
            let needs_macro_identity = ask.want == Want::Definition
                && call
                    .path()
                    .and_then(|path| path.segment())
                    .and_then(|segment| segment.name_ref())
                    .is_some_and(|name| matches!(name.text(), "thread_local" | "println" | "vec"));
            !needs_macro_identity && crate::expansion::irrelevant(context, &call)
        });
    let result = crate::trace::step(crate::trace::Step::Question(ask.want), || match ask.want {
        Want::ThreadLocalConstCalls(initializer) => {
            crate::thread_local_const::calls(sema, context.listed, source, ask.span, initializer)
        },
        Want::CreateDir => create_dir(sema, source, ask.span),
        Want::MutexAtomicType => crate::mutex_atomic::of(sema, source, ask.span),
        Want::DivergingCall => crate::diverging_call::of(sema, source, ask.span),
        Want::ActiveCellInitializer => crate::cell_initializer::of(sema, source, ask.span),
        Want::FutureCheck(check) => crate::future_check::of(sema, source, ask.span, check),
        Want::Definition | Want::Expansion if skipped => Ok(Answer::Expansion(Expansion {
            pruned: true,
            ..Expansion::default()
        })),
        Want::CStringLength => crate::c_string_length::of(sema, source, ask.span),
        Want::PrimitiveNanConstant => crate::primitive_nan::of(sema, source, ask.span),
        Want::ExplImplCloneOnCopy => crate::expl_impl_clone_on_copy::of(sema, source, ask.span),
        Want::IndexRefutableSlice => crate::index_refutable_slice::of(sema, source, ask.span),
        Want::FloatComparison => crate::float_cmp::of(sema, source, ask.span),
        Want::FloatConstValue => crate::float_cmp_const::value(sema, source, ask.span),
        Want::ManualMemcpy => crate::manual_memcpy::of(sema, source, ask.span),
        Want::ReusedNonCopyKey => crate::map_key::reused(sema, source, ask.span),
        Want::EquivalentSortKeys => crate::sort_keys::of(sema, source, ask.span),
        Want::BoundedRangeIndex => crate::bounded_range_index::of(sema, source, ask.span),
        Want::MapOr => crate::map_or_predicate::of(sema, source, ask.span),
        Want::AsciiComparison => crate::string_facts::ascii_comparison(sema, source, ask.span),
        Want::AsciiReceiver => crate::ascii_receiver::of(sema, source, ask.span),
        Want::LoopMacro => crate::loop_macro::of(sema, source, ask.span),
        Want::InfiniteLoop => crate::infinite_loop::of(sema, source, ask.span),
        Want::UseSelfPattern => crate::use_self::pattern(sema, source, ask.span),
        Want::UseSelfSignatureType => crate::use_self::signature_type(sema, source, ask.span),
        Want::UseSelfTraitDeclaration => crate::trait_use_self::of(sema, source, ask.span),
        Want::UseSelfExpression => crate::expression_use_self::of(sema, source, ask.span),
        Want::UseSelfRecursiveType => crate::recursive_use_self::of(sema, source, ask.span),
        Want::ManualPopIf => crate::manual_pop_if::of(sema, source, ask.span),
        Want::Definition => match node::<ast::MacroCall>(source, ask.span) {
            Some(call) => crate::expansion::named(sema, &call, context.listed)
                .map(Answer::Definition)
                .ok_or(Reason::Unresolved),
            None => definition(sema, source, ask.span),
        },
        Want::SameBooleanConstructor(second) => {
            crate::same_boolean_constructor::of(sema, source, ask.span, second)
        },
        Want::UncheckedSibling => crate::unchecked_sibling::of(sema, source, ask.span),
        Want::RedundantPubCrate => crate::redundant_pub_crate::of(sema, context, source, ask.span),
        Want::DormantTupleItem => crate::dormant_tuple_item::of(sema, context, source, ask.span),
        Want::RegexPattern => crate::regex_pattern::of(source, ask.span),
        Want::RegexConstructor => crate::regex_pattern::constructor(sema, source, ask.span),
        Want::Expansion => match node::<ast::MacroCall>(source, ask.span) {
            Some(call) => Ok(Answer::Expansion(crate::expansion::of(
                sema, context, &call,
            ))),
            None => node::<ast::Attr>(source, ask.span)
                .ok_or(Reason::NoNode)
                .and_then(|attr| crate::derives::resolve(sema, &attr, context.listed)),
        },
        Want::FileIo(kind) => crate::file_io::of(sema, source, ask.span, kind),
        Want::MacroOperand(operand) => crate::macro_operand::of(sema, source, ask.span, operand),
        Want::LocalMacroInvocations => {
            crate::macro_operand::local_macro_invocations(sema, source, ask.span)
        },
        Want::FormatCapture(kind) => crate::macro_operand::capture(sema, source, ask.span, kind),
        Want::FormattingBorrow(kind) => {
            crate::formatting_borrow::answer(sema, source, ask.span, kind)
        },
        Want::ExplicitWrite => crate::explicit_write::of(sema, source, ask.span),
        Want::PrintedRawPointerOperations => {
            crate::printed_pointer::of(sema, source, ask.span, &mut context.exported.borrow_mut())
        },
        Want::StandardAssignOperator => crate::standard_assign_operator::of(sema, source, ask.span),
        Want::OperatorReference => crate::operator_reference::of(sema, source, ask.span),
        Want::UnsafeOperations => crate::unsafe_operations::of(sema, source, ask.span),
        Want::PointerCheck(check) => crate::pointers::answer(sema, source, ask.span, check),
        Want::Type => expression(sema, source, ask.span, false, context.listed),
        Want::MismatchedBitWidth => crate::mismatched_bit_width::of(sema, source, ask.span),
        Want::RedundantOwnedClone => crate::implicit_clone::redundant_owned(sema, source, ask.span),
        Want::NonZeroConversion => crate::non_zero_conversion::answer(sema, source, ask.span),
        Want::AdtTypeParameterNames => crate::adt_type_parameter_names::of(sema, source, ask.span),
        Want::ManualBitWidth => crate::mismatched_bit_width::manual(sema, source, ask.span),
        Want::UnnecessaryCastSource => crate::unnecessary_cast::source(sema, source, ask.span),
        Want::IdentityMatch => crate::identity_match::preserved(sema, source, ask.span),
        Want::UnitMapCallback => crate::option_map_unit_fn::of(sema, source, ask.span),
        Want::Unit => {
            let expr = if let Some(expr) = node::<ast::Expr>(source, ask.span) {
                expr
            } else {
                let range = TextRange::new(ask.span.start.into(), ask.span.end.into());
                let call = source
                    .syntax()
                    .covering_element(range)
                    .ancestors()
                    .find_map(ast::MacroCall::cast)
                    .ok_or(Reason::NoNode)?;
                let name = call
                    .path()
                    .and_then(|path| path.segment())
                    .and_then(|segment| segment.name_ref())
                    .ok_or(Reason::NoNode)?;
                if !matches!(
                    name.text(),
                    "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne"
                ) {
                    return Err(Reason::NoNode);
                }
                if !crate::assertion_division::core_macro(sema, &call, name.text())
                    .ok_or(Reason::Unresolved)?
                {
                    return Ok(Answer::Holds(false));
                }
                sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?;
                crate::macro_operand::written_operand(sema, source, ask.span, Some)
                    .ok_or(Reason::NoNode)?
            };
            let ty = sema
                .type_of_expr(&expr)
                .ok_or(Reason::UnknownType)?
                .original;
            if ty.contains_unknown() {
                Err(Reason::UnknownType)
            } else {
                Ok(Answer::Holds(ty.is_unit()))
            }
        },
        Want::NonBorrowingCallOutputs => {
            crate::non_borrowing_call_outputs::of(sema, source, ask.span)
        },
        Want::RedundantTypeAnnotation => {
            crate::redundant_type_annotation::of(sema, source, ask.span)
        },
        Want::ResultUnit => crate::unit_result::of(sema, source, ask.span),
        Want::StandardVariant(variant) => {
            crate::pattern_shape::standard_variant(sema, source, ask.span, variant)
        },
        Want::RedundantMatchesPattern(pattern) => {
            crate::pattern_shape::redundant_matches_pattern(sema, source, ask.span, pattern)
        },
        Want::ExhaustiveType => crate::pattern_shape::exhaustive_type(sema, source, ask.span),
        Want::NegatablePredicate => crate::predicate_negation::of(sema, source, ask.span),
        Want::LocalBooleanCall => {
            let call = node::<ast::MacroCall>(source, ask.span).ok_or(Reason::NoNode)?;
            crate::macro_scope::boolean_call(sema, context.file, &call).map(Answer::Holds)
        },
        Want::Boolean => {
            let expr = node::<ast::Expr>(source, ask.span).ok_or(Reason::NoNode)?;
            let info = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
            Ok(Answer::Holds(info.original.is_bool()))
        },
        Want::BooleanConstant(expected) => {
            let expr = node::<ast::Expr>(source, ask.span).ok_or(Reason::NoNode)?;
            let value = crate::assertion_constant::boolean(sema, &expr)
                .map(|evaluation| *evaluation.value());
            Ok(Answer::Holds(value == Some(expected)))
        },
        Want::StringFact(fact) => crate::string_facts::answer(sema, source, ask.span, fact),
        Want::StringEmptiness => crate::const_is_empty::of(sema, source, ask.span),
        Want::RequiresInitialization(target) => {
            crate::initialization::answer(sema, source, ask.span, target)
        },
        Want::Receiver => expression(sema, source, ask.span, true, context.listed),
        Want::StringSlice => {
            let expr = node::<ast::Expr>(source, ask.span).ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&expr)
                .ok_or(Reason::UnknownType)?
                .adjusted();
            Ok(Answer::Holds(
                ty.as_reference().is_some_and(|(inner, _)| inner.is_str()),
            ))
        },
        Want::UselessAsRef => crate::useless_asref::of(sema, source, ask.span),
        Want::OptionAsRefClone => crate::useless_asref::option_as_ref_clone(sema, source, ask.span),
        Want::Listed => crate::resolved::listed(sema, source, ask.span, context.listed),
        Want::PublicUnderscoreField(policy) => {
            crate::public_underscore_field::of(sema, source, ask.span, policy)
        },
        Want::InclusiveRangeArgument => crate::range_argument::of(sema, source, ask.span),
        Want::StdReexport => crate::written_types::std_reexport(sema, source, ask.span),
        Want::BuiltinTypePath => crate::written_types::builtin_type_path(sema, source, ask.span),
        Want::StandardTrait(standard) => {
            crate::standard_trait::of(sema, source, ask.span, standard)
        },
        Want::NonNullIdentity => crate::nonnull_identity::of(sema, source, ask.span),
        Want::SmallBoxReturn => crate::unnecessary_box_returns::of(sema, source, ask.span),
        Want::ReferenceBinding => crate::ref_binding_to_reference::of(sema, source, ask.span),
        Want::CopyArgumentSize => crate::large_types_passed_by_value::of(sema, source, ask.span),
        Want::WildErrorPanic => crate::match_wild_err_arm::of(sema, source, ask.span),
        Want::PathBufPush => crate::pathbuf_init_then_push::of(sema, source, ask.span),
        Want::FallibleFrom => crate::fallible_impl_from::of(sema, source, ask.span),
        Want::PossibleInfiniteConsumer => crate::maybe_infinite_iter::of(sema, source, ask.span),
        Want::PointerAlignment => crate::cast_ptr_alignment::of(sema, source, ask.span),
        Want::NonIteratorReturn => crate::iter_not_returning_iterator::of(sema, source, ask.span),
        Want::SelfNeedsMustUse => crate::return_self_not_must_use::of(
            sema,
            source,
            ask.span,
            &mut context.exported.borrow_mut(),
        ),
        Want::ByteSliceCount => crate::naive_bytecount::of(sema, source, ask.span),
        Want::FormatToString => crate::format_collect::of(sema, source, ask.span),
        Want::OptionMapper => crate::flat_map_option::of(sema, source, ask.span),
        Want::JoinedStrings => crate::unnecessary_join::of(sema, source, ask.span),
        Want::PathBufferPush => crate::path_buf_push_overwrite::of(sema, source, ask.span),
        Want::DirectFileRead => crate::verbose_file_reads::of(sema, source, ask.span),
        Want::OptionParameterMap => crate::single_option_map::of(sema, source, ask.span),
        Want::BoxedAnyCoercion => crate::coerce_container_to_any::of(sema, source, ask.span),
        Want::GuardScalar => crate::significant_drop_in_scrutinee::of(sema, source, ask.span),
        Want::EmptyReferent => crate::uninhabited_references::of(sema, source, ask.span),
        Want::HasherConstructor(parameter) => {
            crate::implicit_hasher::constructor(sema, source, ask.span, parameter)
        },
        Want::ImplicitHasher => crate::implicit_hasher::of(sema, source, ask.span),
        Want::MissingDebugFields => crate::missing_fields_in_debug::of(sema, source, ask.span),
        Want::TightenGuard => crate::significant_drop_tightening::of(sema, source, ask.span),
        Want::TransmuteLayout => crate::transmute_undefined_repr::of(sema, source, ask.span),
        Want::GenericErrorLarge => crate::generic_result_error::of(sema, source, ask.span),
        Want::MacroFloatWidth => crate::macro_precision::of(sema, source, ask.span),
        Want::StrCloneInto => crate::str_clone_into::of(sema, source, ask.span),
        Want::AsyncDebugMut => crate::async_debug_mut::of(sema, source, ask.span),
        Want::ForwardFormat => crate::forwarded::of(
            sema,
            source,
            ask.span,
            "format",
            crate::forward_format::accepts,
        ),
        Want::ForwardVec => {
            crate::forwarded::of(sema, source, ask.span, "vec", crate::forward_vec::accepts)
        },
        Want::CollectPush => crate::collect_push::of(sema, source, ask.span),
        Want::BorrowedTemporary => crate::borrowed_temporary::of(sema, source, ask.span),
        Want::BorrowedBoxTarget => crate::written_types::borrowed_payload(sema, source, ask.span),
        Want::WrittenTypeSized => crate::written_types::sized(sema, source, ask.span),
        Want::PointeeAlignmentAtLeast(requested) => {
            crate::written_types::alignment(sema, source, ask.span, requested)
        },
        Want::WrittenTypeSmallerThan(bytes) => {
            crate::written_types::smaller_than(sema, source, ask.span, bytes)
        },
        Want::SizedBox => crate::boxed_defaults::sized_destination(sema, source, ask.span),
        Want::BoxDefault => crate::boxed_defaults::of(sema, source, ask.span),
        Want::EmptyVector => crate::vector::empty(sema, source, ask.span),
        Want::StandardRepeat => crate::vector::standard_repeat(sema, source, ask.span),
        Want::RepeatVectorCapacity => crate::vector::repeated_capacity(sema, source, ask.span),
        Want::RepeatedReferenceCounted => crate::vector::repeated_pointer(sema, source, ask.span),
        Want::ArrayInsteadOfVector => crate::useless_vec::of(sema, source, ask.span),
        Want::SameDrainCollection => crate::vector::same_drain_collection(sema, source, ask.span),
        Want::SliceVecCollect => crate::slice_vec_collect::of(sema, source, ask.span),
        Want::ClearWithDrain => crate::clear_with_drain::of(sema, source, ask.span),
        Want::ManualSliceFill => crate::manual_slice_fill::of(sema, source, ask.span),
        Want::MustUse => crate::resolved::must_use(sema, source, ask.span),
        Want::MustUseType => {
            crate::resolved::must_use_type(sema, source, ask.span).map(Answer::Holds)
        },
        Want::MustUseFunction => {
            crate::resolved::must_use_function(sema, source, ask.span).map(Answer::Holds)
        },
        Want::CopyClone => crate::copy_clone::of(sema, source, ask.span),
        Want::ClonedCopyItem => crate::cloned_copy_item::of(sema, source, ask.span),
        Want::TraitImplementation(check) => {
            crate::trait_impls::of(sema, source, ask.span, check, &context.exported)
        },
        Want::MethodForwardingClosure => crate::method_forwarding::of(sema, source, ask.span),
        Want::ForwardingClosure => {
            crate::forwarding::of(sema, source, ask.span, ForwardingModel::Conservative)
        },
        Want::ClippyForwardingClosure => {
            crate::forwarding::of(sema, source, ask.span, ForwardingModel::Clippy)
        },
        Want::NeedlessBorrow => crate::needless_borrow::of(sema, source, ask.span),
        Want::TemporaryGenericBorrow => crate::temporary_generic_borrow::of(sema, source, ask.span),
        Want::CloneConversion => crate::implicit_clone::of(sema, source, ask.span),
        Want::CloneOnRefPtr => crate::clone_on_ref_ptr::of(sema, source, ask.span),
        Want::PrintDbg => crate::print_dbg::of(sema, source, ask.span),
        Want::BoxedClone => crate::assigning_clone::boxed(sema, source, ask.span),
        Want::FormatClone => crate::assigning_clone::formatted(sema, source, ask.span),
        Want::AssigningClone => crate::assigning_clone::of(sema, source, ask.span),
        Want::DefaultEquivalentBorrow => {
            crate::default_equivalent_borrow::of(sema, source, ask.span)
        },
        Want::DefaultEquivalentConstructor => {
            crate::default_equivalent_constructor::of(sema, source, ask.span)
        },
        Want::DefaultFieldUpdate => crate::default_field_update::of(sema, source, ask.span),
        Want::DefaultTraitAccess => crate::default_trait_access::of(sema, source, ask.span),
        Want::BorrowDerefRef => crate::borrow_deref_ref::of(sema, source, ask.span),
        Want::EagerDeref => crate::eager_deref::of(sema, source, ask.span),
        Want::ExplicitAutoDeref => crate::explicit_auto_deref::of(sema, source, ask.span),
        Want::UnwrapInResult => crate::unwrap_in_result::of(sema, source, ask.span),
        Want::ResultAssertion => crate::assertions_on_result_states::of(sema, source, ask.span),
        Want::TryErr => crate::try_err::of(sema, source, ask.span),
        Want::SingleCallFn => crate::single_call_fn::of(sema, source, ask.span),
        Want::UnusedPeekable => crate::unused_peekable::of(sema, source, ask.span),
        Want::SameNameMethod => crate::same_name_method::of(sema, source, ask.span),
        Want::SingleIterator => crate::iter_on_single_items::of(sema, source, ask.span),
        Want::EmptyIterator => crate::iter_on_empty_collections::of(sema, source, ask.span),
        Want::StrToString => crate::str_to_string::of(sema, source, ask.span),
        Want::MissingTraitMethods => crate::missing_trait_methods::of(sema, source, ask.span),
        Want::ComparisonChain => crate::comparison_chain::of(sema, source, ask.span),
        Want::FullDrain => crate::iter_with_drain::of(sema, source, ask.span),
        Want::FloatLoop => crate::while_float::of(sema, source, ask.span),
        Want::InstantElapsed => crate::manual_instant_elapsed::of(sema, source, ask.span),
        Want::ForgottenValue => crate::mem_forget::of(sema, source, ask.span),
        Want::UntypedLet => crate::let_underscore_untyped::of(sema, source, ask.span),
        Want::PanicInResult => crate::panic_in_result_fn::of(sema, source, ask.span),
        Want::DerefMethod => crate::explicit_deref_method::of(sema, source, ask.span),
        Want::UnnecessaryToOwned => crate::unnecessary_to_owned::of(sema, source, ask.span),
        Want::ClonedRefToSliceRefs => crate::cloned_ref_to_slice_refs::of(sema, source, ask.span),
        Want::AssertionDivisions => crate::assertion_division::of(sema, source, ask.span),
        Want::DebugAssertionMutation => crate::debug_assert_mutation::of(sema, source, ask.span),
        Want::AssertionEmptiness => crate::assertion_emptiness::of(sema, source, ask.span),
        Want::CollectionUse(kind) => crate::collection_use::of(sema, source, ask.span, kind),
        Want::NeedlessCollect(kind) => crate::needless_collect::of(sema, source, ask.span, kind),
        Want::OrdMinMax => crate::collection_use::ord(sema, source, ask.span),
        Want::PrimitiveIntegerBound => crate::integer_bound::of(sema, source, ask.span),
        Want::PartialEqualityMethod => crate::collection_use::partial_eq(sema, source, ask.span),
        Want::ClippyClosureOutputs => {
            crate::numeric_fallback::closure_outputs(sema, source, ask.span)
        },
        Want::NumericFallback => crate::numeric_fallback::of(sema, source, ask.span),
        Want::IteratorFilterSome => {
            crate::iterator_filter::Predicate::Some.answer(sema, source, ask.span)
        },
        Want::IteratorFilterOk => {
            crate::iterator_filter::Predicate::Ok.answer(sema, source, ask.span)
        },
        Want::VolatileRecord => crate::volatile_record::of(sema, source, ask.span),
        Want::IntegerCastTarget => crate::integer_cast_target::of(sema, source, ask.span),
        Want::OptionIfLetExtraction => crate::question_mark_if_let::option(sema, source, ask.span),
        Want::ResultIfLetPropagation => crate::question_mark_if_let::result(sema, source, ask.span),
        Want::NeedlessQuestionMark => crate::needless_question_mark::of(sema, source, ask.span),
        Want::IgnoredErrors => crate::error_mapping::of(sema, source, ask.span),
        Want::IteratorMap(kind) => crate::iterator_maps::of(sema, source, ask.span, kind),
        Want::MapFallback => crate::map_fallback::of(sema, source, ask.span),
        Want::MacroMapFallback(form) => crate::macro_map_fallback::of(sema, source, ask.span, form),
        Want::DirectGuardedExtraction => {
            crate::panicking_extraction::direct(sema, source, ask.span)
        },
        Want::CompoundResultUnwrap => crate::compound_result_unwrap::of(sema, source, ask.span),
        Want::StandardItem(item) => crate::standard_item::of(sema, source, ask.span, item),
        Want::SliceBytes => crate::slice_bytes::of(sema, source, ask.span).map(Answer::SliceBytes),
        Want::ProjectedBorrow(value) => crate::projected_borrow::of(sema, source, ask.span, value),
        Want::OrderedProjection(bound) => {
            crate::ordered_projection::of(sema, source, ask.span, bound)
        },
        Want::OwnedComparison(other) => crate::owned_comparison::of(sema, source, ask.span, other),
        Want::SameType(other) => {
            crate::expression_relation::same_type(sema, source, ask.span, other)
        },
        Want::SameWrittenType(other) => {
            let left = node::<ast::Type>(source, ask.span).ok_or(Reason::NoNode)?;
            let right = node::<ast::Type>(source, other).ok_or(Reason::NoNode)?;
            let left_type = sema.resolve_type(&left).ok_or(Reason::UnknownType)?;
            let right_type = sema.resolve_type(&right).ok_or(Reason::UnknownType)?;
            if left_type.contains_unknown() || right_type.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            Ok(Answer::Holds(left_type == right_type))
        },
        Want::GlobMember(import) => crate::definition::glob_member(sema, source, ask.span, import),
        Want::UnadjustedOrSamePayload(other) => {
            crate::expression_relation::unadjusted_or_same_payload(sema, source, ask.span, other)
        },
        Want::SameLocal(other) => {
            crate::expression_relation::same_local(sema, source, ask.span, other)
        },
        Want::SameReferent(other) => {
            crate::expression_relation::same_referent(sema, source, ask.span, other)
        },
        Want::MapFunctionItem => crate::map_result::function_item(sema, source, ask.span),
        Want::UnadjustedMapCall => crate::map_result::of(sema, source, ask.span),
        Want::UnadjustedExpression => {
            let expr = node::<ast::Expr>(source, ask.span).ok_or(Reason::NoNode)?;
            let info = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
            if info.original.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            Ok(Answer::Holds(!info.has_adjustment()))
        },
        Want::LiteralExtraction => crate::literal_extraction::of(sema, source, ask.span),
        Want::GuardedMacroUnwrap(range) => {
            crate::checked_unwrap::in_macro(sema, source, context.file, ask.span, range)
        },
        Want::PanickingMacroUnwrap(range) => {
            crate::checked_unwrap::panicking_in_macro(sema, source, ask.span, range)
        },
        Want::BorrowedUnwrap => crate::panicking_extraction::borrowed(sema, source, ask.span),
        Want::PanickingExtraction => crate::panicking_extraction::of(sema, source, ask.span),
        Want::BuiltinOptionEnv => match node::<ast::MacroCall>(source, ask.span) {
            Some(call) => crate::option_env_forward::of(sema, &call),
            None => crate::builtin_option_env::of(sema, source, ask.span),
        },
        Want::DebugDiscardedVariant => crate::debug_discarded_variant::of(sema, source, ask.span),
        Want::StandardDefaultFallback => crate::default_fallback::of(sema, source, ask.span),
        Want::IdentityConversion => crate::identity::of(sema, source, ask.span),
        Want::RepeatedTraitBound(other) => {
            crate::trait_bound_duplicates::repeated(sema, source, ask.span, other)
        },
        Want::TraitBoundDuplicates => crate::trait_bound_duplicates::of(sema, source, ask.span),
        Want::EagerFallback => crate::eager_fallback::of(sema, source, ask.span),
        Want::IteratorCheck(check) => crate::iterator_steps::of(sema, source, ask.span, check),
        Want::IteratorIdentity => crate::iterator_identity::of(sema, source, ask.span),
        Want::MustUseCandidate => crate::candidate::must_use_candidate(
            sema,
            source,
            ask.span,
            &mut context.exported.borrow_mut(),
        ),
        Want::ExportedTraitMethod => crate::documentation::exported_trait_method(
            sema,
            source,
            ask.span,
            &mut context.exported.borrow_mut(),
        ),
        Want::ImplementsError => crate::error_impl_error::of(sema, source, ask.span),
        Want::StringReference => crate::inefficient_to_string::of(sema, source, ask.span),
        Want::BorrowedComparison(other) => {
            crate::owned_comparison::borrowed(sema, source, ask.span, other)
        },
        Want::SwapVector => crate::swap_place::vector(sema, source, ask.span),
        Want::SwapRecord => crate::swap_place::record(sema, source, ask.span),
        Want::IterWithoutIntoIter => crate::iter_without_into_iter::of(
            sema,
            source,
            ask.span,
            &mut context.exported.borrow_mut(),
        ),
        Want::ExportedAdt => crate::documentation::exported_adt(
            sema,
            source,
            ask.span,
            &mut context.exported.borrow_mut(),
        ),
        Want::ExportedFunction => crate::documentation::exported_function(
            sema,
            source,
            ask.span,
            &mut context.exported.borrow_mut(),
        ),
        Want::ResultReturn => crate::documentation::result_return(sema, source, ask.span),
        Want::PanicAny => crate::resolved::panic_any(sema, source, ask.span),
        Want::DropsCopy => crate::resolved::drops_copy(sema, source, ask.span),
        Want::DropsReference => crate::dropping_references::of(sema, source, ask.span),
        Want::ForgetsCopy => crate::forgetting_copy_types::of(sema, source, ask.span),
        Want::ForgetsReference => crate::forgetting_references::of(sema, source, ask.span),
        Want::LocalFloatInfinities => crate::float_infinities::of(sema, source, ask.span),
        Want::MovableFallbackInput(input) => {
            crate::question_mark_if_let::movable_input(sema, source, ask.span, input)
        },
        Want::CopyValue => {
            if let Some(parameter) = node::<ast::SelfParam>(source, ask.span) {
                let function = parameter
                    .syntax()
                    .ancestors()
                    .find_map(ast::Fn::cast)
                    .ok_or(Reason::NoNode)?;
                let receiver = sema
                    .to_def(&function)
                    .and_then(|f| f.self_param(sema.db))
                    .ok_or(Reason::Unresolved)?;
                let krate = receiver.parent_fn().module(sema.db).krate(sema.db);
                let copy = ra_ap_hir::Trait::lang(sema.db, krate, ra_ap_hir::LangItem::Copy)
                    .ok_or(Reason::Unresolved)?;
                let ty = receiver.ty(sema.db);
                if ty.contains_unknown() {
                    return Err(Reason::UnknownType);
                }
                return Ok(Answer::Holds(ty.impls_trait(sema.db, copy, &[])));
            }
            let expr = node::<ast::Expr>(source, ask.span).ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&expr)
                .ok_or(Reason::UnknownType)?
                .original;
            if ty.is_unknown() {
                return Err(Reason::UnknownType);
            }
            Ok(Answer::Holds(ty.is_copy(sema.db)))
        },
        Want::LegacyNumeric => crate::legacy_numeric::of(sema, source, ask.span, context.file),
        Want::OrderedDrop => crate::needs_drop::pattern(sema, source, ask.span),
        Want::EquivalentIfBranches => crate::equivalent_if_branches::of(sema, source, ask.span),
        Want::SharedIfBranches => crate::shared_if_branches::of(sema, source, ask.span),
        Want::SharedMatchTail => crate::shared_match_tail::of(sema, source, ask.span),
        Want::NeedsDrop => crate::needs_drop::of(sema, source, ask.span),
        Want::UnusedAllocation => crate::unused_allocation::of(sema, source, ask.span),
        Want::CollectionWriteOnly => crate::collection_write_only::of(sema, source, ask.span),
        Want::ZeroSizedMapValue => crate::zero_sized_map_values::of(sema, source, ask.span),
        Want::LargeResultAlias(bytes) => {
            crate::written_types::large_result_alias(sema, source, ask.span, bytes)
        },
        Want::MutableKeyFields => crate::mutable_key_fields::of(sema, source, ask.span),
        Want::VariantSizes => crate::variants::sizes(sema, source, ask.span),
        Want::Operator => {
            if let Some(binary) = node::<ast::BinExpr>(source, ask.span) {
                Ok(Answer::Holds(sema.resolve_bin_expr(&binary).is_some()))
            } else {
                let unary = node::<ast::PrefixExpr>(source, ask.span).ok_or(Reason::NoNode)?;
                Ok(Answer::Holds(sema.resolve_prefix_expr(&unary).is_some()))
            }
        },
        Want::BorrowInteriorMutableConst => crate::const_borrow::of(sema, source, ask.span),
        Want::EqualWrittenOperands => crate::equal_operands::of(sema, source, ask.span),
        Want::LifetimeFreeTrait => crate::resolved::lifetime_free_trait(sema, source, ask.span),
        Want::CompleteUpdate => crate::record_update::of(sema, source, ask.span),
        Want::SameRecordSource => {
            crate::unnecessary_struct_initialization::same_type(sema, source, ask.span)
        },
        Want::SliceDeref => crate::slice_deref::of(sema, source, ask.span),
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
        Want::NeedlessMutableVecReference => {
            crate::needless_pass_by_ref_mut::of(sema, source, ask.span)
        },
        Want::Stability => crate::stability::of(sema, source, ask.span),
        Want::PatternEquality => crate::equatable_if_let::of(sema, source, ask.span),
        Want::PatternAdjustment => crate::pattern_type_mismatch::adjustment(sema, source, ask.span),
        Want::UnderscoreItemUse => crate::used_underscore_items::of(sema, source, ask.span),
        Want::UnusedInertBinding => crate::no_effect_underscore_binding::of(sema, source, ask.span),
        Want::RecordFields => match node::<ast::RecordExpr>(source, ask.span) {
            Some(record) => crate::record_assignment::of(sema, &record),
            None => crate::unnecessary_rest_pattern::of(sema, source, ask.span),
        },
        Want::UnderscoreBindingUse => crate::underscore_binding::of(sema, source, ask.span),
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
        Want::FunctionPointerCast => crate::function_pointer_cast::of(sema, source, ask.span),
        Want::FunctionItemCast => crate::function_item_cast::of(sema, source, ask.span),
        Want::TupleArrayConversion => crate::tuple_array_conversion::of(sema, source, ask.span),
        Want::ClippyIntegerCastOperand => {
            crate::cast_operand::of(sema, source, ask.span, CastModel::Clippy)
        },
        Want::UnsignedOperands => crate::unsigned::of(sema, source, ask.span),
        Want::SharedSlice => crate::indexing::shared_slice(sema, source, ask.span),
        Want::Indexing => crate::indexing::of(sema, source, ask.span),
        Want::UnitVariantPattern => crate::pattern_shape::unit_variant(sema, source, ask.span),
        Want::InfallibleTuplePattern => {
            crate::pattern_shape::infallible_tuple(sema, source, ask.span)
        },
        Want::IrrefutableBindingPattern => {
            crate::pattern_shape::single_binding(sema, source, ask.span)
        },
        Want::RenamedTraitParameter => crate::trait_parameter_name::renamed(sema, source, ask.span),
        Want::WrittenIdentifierBinding => {
            crate::pattern_shape::written_identifier_binding(sema, source, ask.span)
        },
        Want::FloatPowiAddend => crate::float_powi::check(sema, source, ask.span),
        Want::FloatLogBase => crate::float_log::specialized(sema, source, ask.span),
        Want::FloatClamp(form) => crate::float_clamp::check(sema, source, ask.span, form),
        Want::MatchesCalls => crate::matches_calls::of(sema, context.file, source, ask.span),
        Want::ImpliedBy => crate::implied_bounds::of(sema, source, ask.span),
        Want::FloatLogDivision => crate::float_log::division(sema, source, ask.span),
        Want::FloatMulAdd => crate::float_mul_add::check(sema, source, ask.span),
        Want::FloatAbs => crate::float_abs::check(sema, source, ask.span),
        Want::FloatAngle => crate::float_angle::check(sema, source, ask.span),
        Want::FloatPower => crate::float_power::check(sema, source, ask.span),
        Want::FloatAccuracy(form) => crate::float_accuracy::check(sema, source, ask.span, form),
        Want::PatternInteger => {
            crate::constant::pattern(sema, source, ask.span).map(Answer::Constant)
        },
        Want::IntegerBoundary => crate::integer_boundary::of(sema, source, ask.span),
        Want::DirectConstant => node::<ast::Expr>(source, ask.span)
            .ok_or(Reason::NoNode)
            .and_then(|expr| crate::constant::direct(sema, &expr))
            .map(Answer::Constant),
        Want::RepeatedPushValue => node::<ast::Expr>(source, ask.span)
            .ok_or(Reason::NoNode)
            .and_then(|expr| crate::constant::repeated_push_value(sema, &expr))
            .map(Answer::Holds),
        Want::ConstEvaluatable => crate::const_evaluatable::of(sema, source, ask.span),
        Want::TimeDurationNanoseconds => crate::time_duration::nanoseconds(sema, source, ask.span),
        Want::StandardSubMethod => {
            crate::time_duration::standard_sub_method(sema, source, ask.span)
        },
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
