use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Provenance};

fn operations(source: &str) -> Vec<String> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Operation::lower(&node).map(|_| node.text().to_string()))
        .collect()
}

#[test]
fn constant_contexts_and_test_functions_are_not_candidates() {
    assert_eq!(
        operations(
            "fn f(x: u8) { x + 1 + 2; -x; x << 1; }
             const C: u8 = 1 + 1;
             const fn c() { 1 + 1; }
             #[test] fn t() { let f = |v| v + 1; }
             #[tokio::test] async fn u() { a + 1; }
             #[cfg(test)] fn h() { b + 2; }"
        ),
        ["x + 1 + 2", "x + 1", "-x", "b + 2"]
    );
}

#[test]
fn only_known_operands_of_one_integer_type_are_reported() -> Result<(), String> {
    let tree = SourceFile::parse("fn f() { a / b; }", Edition::Edition2024).tree();
    let operation = tree
        .syntax()
        .descendants()
        .find_map(|node| Operation::lower(&node))
        .ok_or("no operation")?;
    let answered = |left: Constant, right: Constant, right_type: &str| {
        let facts = operation
            .asks(&[])
            .into_iter()
            .map(|ask| {
                let first =
                    ask.span.start == operation.asks(&[]).first().map_or(0, |a| a.span.start);
                Fact {
                    ask,
                    provenance: Provenance::Source,
                    answer: match ask.want {
                        Want::CollectionWriteOnly
                        | Want::TupleArrayConversion
                        | Want::DormantTupleItem
                        | Want::ActiveCellInitializer
                        | Want::UnsafeOperations
                        | Want::RepeatedPushValue
                        | Want::LocalMacroInvocations
                        | Want::OperatorReference
                        | Want::PrimitiveNanConstant
                        | Want::ClonedCopyItem
                        | Want::NonZeroConversion
                        | Want::RedundantOwnedClone
                        | Want::CreateDir
                        | Want::DerefMethod
                        | Want::UntypedLet
                        | Want::PanicInResult
                        | Want::FloatLoop
                        | Want::InstantElapsed
                        | Want::ForgottenValue
                        | Want::MissingTraitMethods
                        | Want::ComparisonChain
                        | Want::FullDrain
                        | Want::SingleCallFn
                        | Want::UnusedPeekable
                        | Want::SameNameMethod
                        | Want::SingleIterator
                        | Want::EmptyIterator
                        | Want::StrToString
                        | Want::UnwrapInResult
                        | Want::ResultAssertion
                        | Want::TryErr
                        | Want::AdtTypeParameterNames
                        | Want::ExplImplCloneOnCopy
                        | Want::IndexRefutableSlice
                        | Want::FloatComparison
                        | Want::FloatConstValue => {
                            Answer::Unavailable(whippy_evidence::Reason::UnknownType)
                        },
                        Want::CompoundResultUnwrap
                        | Want::OptionIfLetExtraction
                        | Want::ResultIfLetPropagation
                        | Want::StandardSubMethod => Answer::Holds(false),
                        Want::WrittenIdentifierBinding
                        | Want::PrintedRawPointerOperations
                        | Want::StandardAssignOperator
                        | Want::FloatAccuracy(_)
                        | Want::FloatPower
                        | Want::FloatAngle
                        | Want::FloatMulAdd
                        | Want::FloatAbs
                        | Want::SameRecordSource
                        | Want::SliceDeref
                        | Want::MutexAtomicType
                        | Want::RedundantTypeAnnotation
                        | Want::FloatLogBase
                        | Want::FloatClamp(_)
                        | Want::MatchesCalls
                        | Want::ImpliedBy
                        | Want::ZeroSizedMapValue
                        | Want::LargeResultAlias(_)
                        | Want::MutableKeyFields
                        | Want::SharedMatchTail
                        | Want::MovableFallbackInput(_)
                        | Want::CopyValue
                        | Want::AssigningClone
                        | Want::LegacyNumeric
                        | Want::OrderedDrop
                        | Want::EquivalentIfBranches
                        | Want::SharedIfBranches
                        | Want::UseSelfTraitDeclaration
                        | Want::UseSelfExpression
                        | Want::UseSelfRecursiveType
                        | Want::MapOr
                        | Want::AsciiComparison
                        | Want::AsciiReceiver
                        | Want::BoundedRangeIndex
                        | Want::ReusedNonCopyKey
                        | Want::EquivalentSortKeys
                        | Want::DivergingCall
                        | Want::UncheckedSibling
                        | Want::SameBooleanConstructor(_)
                        | Want::FloatLogDivision
                        | Want::FloatPowiAddend
                        | Want::RenamedTraitParameter
                        | Want::UnnecessaryCastSource
                        | Want::RedundantPubCrate
                        | Want::TraitBoundDuplicates
                        | Want::RepeatedTraitBound(_)
                        | Want::BooleanConstant(_) => {
                            Answer::Unavailable(whippy_evidence::Reason::UnknownType)
                        },
                        Want::Constant => Answer::Constant(if first { left } else { right }),
                        Want::TimeDurationNanoseconds => Answer::Constant(Constant::Unknown),
                        Want::Type
                        | Want::Receiver
                        | Want::Definition
                        | Want::ManualPopIf
                        | Want::Expansion
                        | Want::Listed
                        | Want::MustUse
                        | Want::ThreadLocalConstCalls(_)
                        | Want::MustUseType
                        | Want::MustUseFunction
                        | Want::CopyClone
                        | Want::MethodForwardingClosure
                        | Want::ForwardingClosure
                        | Want::ClippyForwardingClosure
                        | Want::NeedlessBorrow
                        | Want::TemporaryGenericBorrow
                        | Want::IgnoredErrors
                        | Want::AssertionDivisions
                        | Want::DebugAssertionMutation
                        | Want::NumericFallback
                        | Want::IteratorFilterSome
                        | Want::IteratorFilterOk
                        | Want::VolatileRecord
                        | Want::IntegerCastTarget
                        | Want::ClippyClosureOutputs
                        | Want::MapFallback
                        | Want::MacroMapFallback(_)
                        | Want::LiteralExtraction
                        | Want::PanickingExtraction
                        | Want::GuardedMacroUnwrap(_)
                        | Want::PanickingMacroUnwrap(_)
                        | Want::BorrowedUnwrap
                        | Want::DirectGuardedExtraction
                        | Want::MismatchedBitWidth
                        | Want::ManualBitWidth
                        | Want::ManualMemcpy
                        | Want::LoopMacro
                        | Want::InfiniteLoop
                        | Want::UseSelfSignatureType
                        | Want::UseSelfPattern
                        | Want::BuiltinOptionEnv
                        | Want::DebugDiscardedVariant
                        | Want::StandardDefaultFallback
                        | Want::IdentityConversion
                        | Want::EagerFallback
                        | Want::NeedlessMutableVecReference
                        | Want::IteratorIdentity
                        | Want::Indexing
                        | Want::SharedSlice
                        | Want::Parameter
                        | Want::ByValue
                        | Want::Stability
                        | Want::PatternEquality
                        | Want::PatternAdjustment
                        | Want::UnderscoreItemUse
                        | Want::UnusedInertBinding
                        | Want::RecordFields
                        | Want::UnderscoreBindingUse
                        | Want::DirectConstant
                        | Want::ConstEvaluatable
                        | Want::PatternInteger
                        | Want::UnsignedOperands
                        | Want::EnumVariantCast
                        | Want::EnumValueCast
                        | Want::BorrowInteriorMutableConst
                        | Want::EqualWrittenOperands
                        | Want::ClippyIntegerCastOperand
                        | Want::ClippyCastSignLoss
                        | Want::CastSignLoss
                        | Want::DirectIntegerCastOperand
                        | Want::FunctionPointerCast
                        | Want::FunctionItemCast
                        | Want::StandardTrait(_)
                        | Want::BoxedClone
                        | Want::PrintDbg
                        | Want::FormatClone
                        | Want::InclusiveRangeArgument
                        | Want::StdReexport
                        | Want::BuiltinTypePath
                        | Want::PublicUnderscoreField(_)
                        | Want::CopyArgumentSize
                        | Want::WildErrorPanic
                        | Want::PathBufPush
                        | Want::FallibleFrom
                        | Want::PossibleInfiniteConsumer
                        | Want::PointerAlignment
                        | Want::NonIteratorReturn
                        | Want::SelfNeedsMustUse
                        | Want::ByteSliceCount
                        | Want::FormatToString
                        | Want::OptionMapper
                        | Want::JoinedStrings
                        | Want::PathBufferPush
                        | Want::DirectFileRead
                        | Want::OptionParameterMap
                        | Want::BoxedAnyCoercion
                        | Want::GuardScalar
                        | Want::EmptyReferent
                        | Want::HasherConstructor(_)
                        | Want::ImplicitHasher
                        | Want::MissingDebugFields
                        | Want::TightenGuard
                        | Want::TransmuteLayout
                        | Want::GenericErrorLarge
                        | Want::MacroFloatWidth
                        | Want::StrCloneInto
                        | Want::AsyncDebugMut
                        | Want::ForwardFormat
                        | Want::ForwardVec
                        | Want::CollectPush
                        | Want::BorrowedTemporary
                        | Want::NonNullIdentity
                        | Want::SmallBoxReturn
                        | Want::ReferenceBinding
                        | Want::BorrowedBoxTarget
                        | Want::RequiresInitialization(_)
                        | Want::WrittenTypeSized
                        | Want::PointeeAlignmentAtLeast(_)
                        | Want::WrittenTypeSmallerThan(_)
                        | Want::BoxDefault
                        | Want::SizedBox
                        | Want::NeedlessQuestionMark
                        | Want::NegatablePredicate
                        | Want::Boolean
                        | Want::LocalBooleanCall
                        | Want::UnitVariantPattern
                        | Want::InfallibleTuplePattern
                        | Want::IrrefutableBindingPattern
                        | Want::Operator
                        | Want::LifetimeFreeTrait
                        | Want::CompleteUpdate
                        | Want::MissingFields
                        | Want::Wildcard
                        | Want::SameArms
                        | Want::MustUseCandidate
                        | Want::VariantSizes
                        | Want::PanicAny
                        | Want::ArrayInsteadOfVector
                        | Want::ManualSliceFill
                        | Want::AssertionEmptiness
                        | Want::BorrowDerefRef
                        | Want::ClonedRefToSliceRefs
                        | Want::CollectionUse(_)
                        | Want::NeedlessCollect(_)
                        | Want::DefaultFieldUpdate
                        | Want::DefaultTraitAccess
                        | Want::DefaultEquivalentConstructor
                        | Want::DefaultEquivalentBorrow
                        | Want::EmptyVector
                        | Want::ExhaustiveType
                        | Want::ExplicitAutoDeref
                        | Want::ExplicitWrite
                        | Want::ExportedTraitMethod
                        | Want::ImplementsError
                        | Want::StringReference
                        | Want::BorrowedComparison(_)
                        | Want::SwapVector
                        | Want::IterWithoutIntoIter
                        | Want::SwapRecord
                        | Want::ExportedAdt
                        | Want::ExportedFunction
                        | Want::FileIo(_)
                        | Want::FormatCapture(_)
                        | Want::IdentityMatch
                        | Want::CloneConversion
                        | Want::IntegerBoundary
                        | Want::IteratorCheck(_)
                        | Want::IteratorMap(_)
                        | Want::MacroOperand(_)
                        | Want::OrdMinMax
                        | Want::PartialEqualityMethod
                        | Want::PointerCheck(_)
                        | Want::PrimitiveIntegerBound
                        | Want::RepeatVectorCapacity
                        | Want::CloneOnRefPtr
                        | Want::RepeatedReferenceCounted
                        | Want::ResultReturn
                        | Want::SameDrainCollection
                        | Want::SliceVecCollect
                        | Want::ClearWithDrain
                        | Want::StandardItem(_)
                        | Want::StandardRepeat
                        | Want::StandardVariant(_)
                        | Want::RedundantMatchesPattern(_)
                        | Want::StringFact(_)
                        | Want::StringEmptiness
                        | Want::TraitImplementation(_)
                        | Want::StringSlice
                        | Want::LocalFloatInfinities
                        | Want::UselessAsRef
                        | Want::OptionAsRefClone
                        | Want::UnadjustedExpression
                        | Want::UnadjustedMapCall
                        | Want::MapFunctionItem
                        | Want::UnitMapCallback
                        | Want::Unit
                        | Want::UnnecessaryToOwned
                        | Want::DropsReference
                        | Want::ForgetsCopy
                        | Want::ForgetsReference
                        | Want::FormattingBorrow(_)
                        | Want::ResultUnit
                        | Want::NonBorrowingCallOutputs
                        | Want::UnusedAllocation
                        | Want::CStringLength
                        | Want::FutureCheck(_)
                        | Want::NeedsDrop
                        | Want::SliceBytes
                        | Want::ProjectedBorrow(_)
                        | Want::OrderedProjection(_)
                        | Want::OwnedComparison(_)
                        | Want::RegexConstructor
                        | Want::RegexPattern
                        | Want::SameReferent(_)
                        | Want::EagerDeref
                        | Want::SameLocal(_)
                        | Want::SameWrittenType(_)
                        | Want::SameType(_)
                        | Want::GlobMember(_)
                        | Want::UnadjustedOrSamePayload(_)
                        | Want::DropsCopy => Answer::Type(Type::Integer(
                            if first { "u8" } else { right_type }.into(),
                        )),
                    },
                }
            })
            .collect::<Facts>();
        operation.check(&facts).is_some()
    };
    assert!(answered(Constant::Runtime, Constant::Runtime, "u8"));
    assert!(!answered(Constant::Runtime, Constant::Integer(2), "u8"));
    assert!(answered(Constant::Integer(2), Constant::Runtime, "u8"));
    assert!(!answered(Constant::Runtime, Constant::Unknown, "u8"));
    assert!(!answered(Constant::Runtime, Constant::Runtime, "u16"));
    Ok(())
}
