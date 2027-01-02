use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Fact, Provenance, Reason};

fn site(source: &str) -> Option<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

fn facts(site: &Site, standard: bool, copy: bool, needs_drop: Option<bool>) -> Facts {
    site.asks()
        .into_iter()
        .map(|ask| {
            let answer = match ask.want {
                Want::TupleArrayConversion
                | Want::ActiveCellInitializer
                | Want::UnsafeOperations => {
                    Answer::Unavailable(whippy_evidence::Reason::UnknownType)
                },
                Want::StandardItem(_) | Want::StandardSubMethod => Answer::Holds(standard),
                Want::ForgetsCopy => Answer::Holds(copy),
                Want::ForgetsReference => Answer::Holds(false),
                Want::NeedsDrop => {
                    needs_drop.map_or(Answer::Unavailable(Reason::UnknownType), Answer::Holds)
                },
                Want::FutureCheck(_)
                | Want::RequiresInitialization(_)
                | Want::MacroOperand(_)
                | Want::FormatCapture(_)
                | Want::FormattingBorrow(_)
                | Want::ExplicitWrite
                | Want::TraitImplementation(_)
                | Want::Type
                | Want::Receiver
                | Want::LocalFloatInfinities
                | Want::StringSlice
                | Want::StandardAssignOperator
                | Want::UselessAsRef
                | Want::OptionAsRefClone
                | Want::CStringLength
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
                | Want::FloatConstValue
                | Want::Definition
                | Want::ManualPopIf
                | Want::RegexPattern
                | Want::RegexConstructor
                | Want::FileIo(_)
                | Want::Constant
                | Want::DirectConstant
                | Want::RepeatedPushValue
                | Want::ConstEvaluatable
                | Want::TimeDurationNanoseconds
                | Want::IntegerBoundary
                | Want::PatternInteger
                | Want::UnsignedOperands
                | Want::DirectIntegerCastOperand
                | Want::FunctionPointerCast
                | Want::FunctionItemCast
                | Want::CastSignLoss
                | Want::ClippyIntegerCastOperand
                | Want::ClippyCastSignLoss
                | Want::EnumVariantCast
                | Want::EnumValueCast
                | Want::Expansion
                | Want::Listed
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
                | Want::WrittenTypeSmallerThan(_)
                | Want::WrittenTypeSized
                | Want::PointeeAlignmentAtLeast(_)
                | Want::BoxDefault
                | Want::SizedBox
                | Want::EmptyVector
                | Want::StandardRepeat
                | Want::RepeatVectorCapacity
                | Want::CloneOnRefPtr
                | Want::RepeatedReferenceCounted
                | Want::ArrayInsteadOfVector
                | Want::ManualSliceFill
                | Want::ClearWithDrain
                | Want::SameDrainCollection
                | Want::SliceVecCollect
                | Want::MustUse
                | Want::MustUseType
                | Want::ThreadLocalConstCalls(_)
                | Want::MustUseFunction
                | Want::CopyClone
                | Want::NeedlessBorrow
                | Want::TemporaryGenericBorrow
                | Want::CloneConversion
                | Want::AssigningClone
                | Want::DefaultFieldUpdate
                | Want::DefaultTraitAccess
                | Want::DefaultEquivalentConstructor
                | Want::DefaultEquivalentBorrow
                | Want::BorrowDerefRef
                | Want::ExplicitAutoDeref
                | Want::UnnecessaryToOwned
                | Want::ClonedRefToSliceRefs
                | Want::ForwardingClosure
                | Want::ClippyForwardingClosure
                | Want::MethodForwardingClosure
                | Want::NumericFallback
                | Want::IteratorFilterSome
                | Want::IteratorFilterOk
                | Want::VolatileRecord
                | Want::CollectionWriteOnly
                | Want::IntegerCastTarget
                | Want::ClippyClosureOutputs
                | Want::AssertionDivisions
                | Want::DebugAssertionMutation
                | Want::AssertionEmptiness
                | Want::CollectionUse(_)
                | Want::NeedlessCollect(_)
                | Want::OrdMinMax
                | Want::PrimitiveIntegerBound
                | Want::PartialEqualityMethod
                | Want::IgnoredErrors
                | Want::MapFallback
                | Want::MacroMapFallback(_)
                | Want::IteratorMap(_)
                | Want::SliceBytes
                | Want::ProjectedBorrow(_)
                | Want::OrderedProjection(_)
                | Want::OwnedComparison(_)
                | Want::SameWrittenType(_)
                | Want::SameType(_)
                | Want::GlobMember(_)
                | Want::UnadjustedOrSamePayload(_)
                | Want::SameReferent(_)
                | Want::EagerDeref
                | Want::SameLocal(_)
                | Want::UnadjustedExpression
                | Want::UnadjustedMapCall
                | Want::MapFunctionItem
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
                | Want::NeedlessQuestionMark
                | Want::IteratorIdentity
                | Want::IteratorCheck(_)
                | Want::Parameter
                | Want::ByValue
                | Want::Stability
                | Want::PatternEquality
                | Want::PatternAdjustment
                | Want::UnderscoreItemUse
                | Want::UnusedInertBinding
                | Want::RecordFields
                | Want::UnderscoreBindingUse
                | Want::MustUseCandidate
                | Want::ExportedTraitMethod
                | Want::ImplementsError
                | Want::StringReference
                | Want::BorrowedComparison(_)
                | Want::SwapVector
                | Want::IterWithoutIntoIter
                | Want::SwapRecord
                | Want::ExportedAdt
                | Want::ExportedFunction
                | Want::ResultReturn
                | Want::PanicAny
                | Want::DropsCopy
                | Want::DropsReference
                | Want::UnusedAllocation
                | Want::VariantSizes
                | Want::Indexing
                | Want::SharedSlice
                | Want::SameArms
                | Want::Wildcard
                | Want::MissingFields
                | Want::LifetimeFreeTrait
                | Want::CompleteUpdate
                | Want::Operator
                | Want::BorrowInteriorMutableConst
                | Want::EqualWrittenOperands
                | Want::NegatablePredicate
                | Want::Boolean
                | Want::LocalBooleanCall
                | Want::UnitVariantPattern
                | Want::InfallibleTuplePattern
                | Want::IrrefutableBindingPattern
                | Want::UnitMapCallback
                | Want::Unit
                | Want::ResultUnit
                | Want::NonBorrowingCallOutputs
                | Want::IdentityMatch
                | Want::StringFact(_)
                | Want::StringEmptiness
                | Want::PointerCheck(_)
                | Want::StandardVariant(_)
                | Want::RedundantMatchesPattern(_)
                | Want::ExhaustiveType
                | Want::CompoundResultUnwrap
                | Want::OptionIfLetExtraction
                | Want::ResultIfLetPropagation
                | Want::WrittenIdentifierBinding
                | Want::PrintedRawPointerOperations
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
                | Want::DormantTupleItem
                | Want::RedundantPubCrate
                | Want::TraitBoundDuplicates
                | Want::RepeatedTraitBound(_)
                | Want::BooleanConstant(_) => Answer::Unavailable(Reason::UnknownType),
            };
            Fact {
                ask,
                answer,
                provenance: Provenance::Source,
            }
        })
        .collect()
}

#[test]
fn reports_only_proven_standard_non_drop_calls() {
    let found = site("fn f(value: Foo) { std::mem::forget(value); }");
    assert!(found.is_some());
    if let Some(found) = found {
        assert!(
            found
                .check(&facts(&found, true, false, Some(false)))
                .is_some()
        );
        assert!(
            found
                .check(&facts(&found, false, false, Some(false)))
                .is_none()
        );
        assert!(
            found
                .check(&facts(&found, true, true, Some(false)))
                .is_none()
        );
        assert!(
            found
                .check(&facts(&found, true, false, Some(true)))
                .is_none()
        );
        assert!(found.check(&facts(&found, true, false, None)).is_none());
    }
}
