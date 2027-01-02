//! The typed facts rules read: what a rule asks about a source range and what
//! the semantic worker answers.
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};
pub mod collection_use;
use collection_use::CollectionUse;
use serde::{Serialize, Deserialize};

/// Cargo's workspace-wide default feature selection for a scan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkspaceFeatures {
    #[default]
    Default,
    NoDefault,
}

/// A served request starts with this frame and commits only on its exact echo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Batch {
    pub sequence: u64,
    pub count: usize,
}

mod indexing;
pub use indexing::{IndexArgument, IndexedCollection, Indexing, RangeEnd};
mod unsigned;
pub use unsigned::{UnsignedOperand, UnsignedOperands, UnsignedWidth};

/// Cast heuristics select distinct questions so answer caches cannot cross policies.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CastModel {
    Values,
    Clippy,
}

/// Moving a dereference out of a wrapper may change when user code runs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForwardingModel {
    Conservative,
    Clippy,
}

/// Byte offsets into the source whose digest the query carries.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Normal,
    Test,
}

/// The compilation a fact holds in.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Unit {
    pub package: String,
    pub target: String,
    pub mode: Mode,
    /// Digest of the unit's cfg options.
    pub cfg: [u8; 32],
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum StringFact {
    StrMethod,
    StringMethod,
    StringOrStrMethod,
    ByteLength,
    Extend,
    ToString,
    DisplayToString,
    FromUtf8,
    RepeatFunction,
    IteratorMethod,
    RepeatMethod,
    OwnedString,
    StringLike,
    RepeatElement,
    Character,
    SplitMethod,
    Byte,
}

/// Immediate consumers for which collecting an iterator is unnecessary.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum NeedlessCollect {
    Length,
    Empty,
    Contains,
    Index,
    IntoIteratorArgument,
    Indirect,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FormatCapture {
    String,
    Str,
    Arguments,
    PointerDebug,
    DebugDisplay,
    FunctionItemReference,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum StandardTrait {
    Drop,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FormattingTrait {
    Display,
    Debug,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MapFallbackForm {
    Explicit,
    IncludeDefault,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MacroOperand {
    StandardFormat,
    StandardPrintln,
    StandardConcat,
    StandardAssertEq,
    AssertionComparison,
    Type(FormatCapture),
    BooleanComparison,
    ConstantAssertion,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum InitTarget {
    Value,
    VectorElement,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MarkerPolicy {
    Resolved,
    Written,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FloatAccuracy {
    ExpMinusOne(Span),
    LogOnePlus { left: Span, right: Span },
    Hypotenuse,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Want {
    /// Whether a written call resolves to the standard filesystem create_dir function.
    CreateDir,
    /// The resolved standard Mutex constructor and its supported primitive payload.
    MutexAtomicType,
    /// Whether a direct call or operator has an original result type of never.
    DivergingCall,
    /// Whether a written expression implements the standard Future trait.
    FutureCheck(FutureCheck),
    /// Whether a constant's active written initializer constructs a standard Cell.
    ActiveCellInitializer,
    /// Whether the value or element must be initialized before it can be used.
    RequiresInitialization(InitTarget),
    /// Evidence about an explicitly written expression passed to a macro.
    MacroOperand(MacroOperand),
    /// Written invocations that resolve to this local macro_rules definition.
    LocalMacroInvocations,
    /// Type of a name captured by a written format template.
    FormatCapture(FormatCapture),
    /// Whether a borrowed formatting argument is Sized and implements Display or Debug.
    FormattingBorrow(FormattingTrait),
    /// Whether an unwrap writes formatting arguments directly to standard I/O.
    ExplicitWrite,
    /// Written raw pointer operations in standard print macro arguments.
    PrintedRawPointerOperations,
    /// Whether a written assignment resolves to a standard owned-string or wrapping Add.
    StandardAssignOperator,
    /// Whether removing a written right borrow preserves a standard Copy operator call.
    OperatorReference,
    /// Count unsafe operations in one written unsafe block.
    UnsafeOperations,
    /// Resolve a directly written trait implementation in its own generic environment.
    TraitImplementation(ImplementationCheck),
    /// The type of an expression before adjustments.
    Type,
    /// Whether a local primitive value comes from a written builtin primitive return type.
    UnnecessaryCastSource,
    /// The type of an expression after autoref, autoderef and coercions.
    Receiver,
    /// The same local float compared with both inherent infinities.
    LocalFloatInfinities,
    /// Whether an adjusted expression is a reference to the string slice type.
    StringSlice,
    /// Whether a standard AsRef or AsMut call preserves its referent and reference depth.
    UselessAsRef,
    /// Whether an Option or Result as_ref call feeds a Clone callback to map.
    OptionAsRefClone,
    /// Whether a call is the standard libc strlen operation on a C string.
    CStringLength,
    /// Whether a written path resolves to the primitive f32 or f64 NaN associated constant.
    PrimitiveNanConstant,
    ExplImplCloneOnCopy,
    IndexRefutableSlice,
    FloatComparison,
    /// Classify a written floating constant or literal without following computed expressions.
    FloatConstValue,
    /// What a call or an import resolves to.
    Definition,
    /// Whether two direct calls use the same tuple constructor.
    SameBooleanConstructor(Span),
    /// Whether a direct call's local inherent item has a matching unsafe sibling.
    UncheckedSibling,
    /// Whether written `pub(crate)` visibility is redundant at an item site.
    RedundantPubCrate,
    /// Whether a crate-local tuple struct or its private inherent method has no active use.
    DormantTupleItem,
    /// Whether a written if expression is a standard collection pop-if pattern.
    ManualPopIf,
    /// Whether a directly written regex pattern is accepted by regex-syntax.
    RegexPattern,
    /// Whether a call resolves to regex::Regex::new from the regex dependency.
    RegexConstructor,
    FileIo(FileIo),
    /// Whether an expression is a compile-time integer.
    Constant,
    /// Evaluate an integer expression without substituting local initializers.
    DirectConstant,
    /// Whether a Vec push argument is a literal, an immutable literal local, or an integer constant.
    RepeatedPushValue,
    /// Whether a written integer expression is one of the supported const-generic arguments.
    ConstEvaluatable,
    /// Evaluate a directly written standard Duration constructor as nanoseconds.
    TimeDurationNanoseconds,
    /// Whether a written method call resolves to the standard Sub trait.
    StandardSubMethod,
    /// Whether a written MIN or MAX denotes an inherent primitive integer bound.
    IntegerBoundary,
    /// A named integer at the end of a written range or standalone pattern.
    PatternInteger,
    /// Bounds of the two operands of a fixed-width unsigned binary expression.
    UnsignedOperands,
    /// Whether the integer cast is direct or a proven reduction can still truncate.
    DirectIntegerCastOperand,
    /// Whether a written cast operand resolves to a function item or function pointer.
    FunctionPointerCast,
    /// Whether a written cast operand retains a resolved function item type.
    FunctionItemCast,
    /// Whether a written tuple/array projection expression is a same-element conversion.
    TupleArrayConversion,
    CastSignLoss,
    ClippyIntegerCastOperand,
    ClippyCastSignLoss,
    EnumVariantCast,
    EnumValueCast,
    /// What a macro invocation and everything inside its expansion invoke.
    Expansion,
    /// Which listed path a method call or a path resolves to.
    Listed,
    /// Canonical path of an ADT defined by the standard library.
    BuiltinTypePath,
    /// Whether a written trait path resolves to this standard lang item.
    StandardTrait(StandardTrait),
    /// Whether a directly accessible public underscore field is eligible in the marker policy.
    PublicUnderscoreField(MarkerPolicy),
    /// Resolve a Box to NonNull conversion through local identity macros.
    NonNullIdentity,
    /// Whether a private function returns a standard Box with a known small payload.
    SmallBoxReturn,
    /// Whether a shared ref binding adds a reference to a shared reference.
    ReferenceBinding,
    /// Layout size of a resolved Copy parameter.
    CopyArgumentSize,
    /// Whether a Result error arm discards the error and invokes standard panic.
    WildErrorPanic,
    /// Whether the push receiver is a standard PathBuf.
    PathBufPush,
    /// Whether a standard From impl contains a panic or fallible unwrap.
    FallibleFrom,
    /// Whether a standard iterator may not terminate.
    PossibleInfiniteConsumer,
    /// Report raw pointer type names and increasing pointee alignments.
    PointerAlignment,
    /// Whether an iterator method returns a non-iterator.
    NonIteratorReturn,
    /// Whether a Self return needs a must_use annotation.
    SelfNeedsMustUse,
    /// Whether the filter counts a u8 needle on a slice iterator.
    ByteSliceCount,
    /// Whether a standard format macro maps into a String collection.
    FormatToString,
    /// Whether Iterator::flat_map receives an Option-returning callable.
    OptionMapper,
    /// Whether the collected sequence contains owned strings.
    JoinedStrings,
    /// Whether push resolves to the standard PathBuf method.
    PathBufferPush,
    /// Whether the path receiver resolves to a standard File read.
    DirectFileRead,
    /// Whether map operates on a standard Option parameter.
    OptionParameterMap,
    /// How a reference to a boxed Any coerces to a trait object.
    BoxedAnyCoercion,
    /// Whether a scalar method uses a temporary standard lock guard.
    GuardScalar,
    /// Whether a return reference or dereference involves an empty enum.
    EmptyReferent,
    /// Whether a written parameter uses a standard hash collection.
    ImplicitHasher,
    /// Does this constructor produce the same collection as the parameter?
    HasherConstructor(Span),
    /// Whether a written Debug builder omits fields.
    MissingDebugFields,
    /// Whether a mutex guard has an earlier safe last use.
    TightenGuard,
    /// Which side of a transmute has unordered fields.
    TransmuteLayout,
    /// Whether the known portion of a generic error reaches the default threshold.
    GenericErrorLarge,
    /// Resolved float width for a supported standard macro argument.
    MacroFloatWidth,
    /// Standard str assignment to a separate String destination.
    StrCloneInto,
    /// Private async parameter with at most a standard debug print use.
    AsyncDebugMut,
    /// Check every expanded use of a forwarded format invocation.
    ForwardFormat,
    /// Check every expanded use of a forwarded vec invocation.
    ForwardVec,
    /// Standard ordered collection followed by pushes and iteration.
    CollectPush,
    /// Standard owned conversion on a borrowed temporary.
    BorrowedTemporary,
    /// Whether a written Box payload permits borrowing the payload directly.
    BorrowedBoxTarget,
    /// Whether a concrete written type is sized and smaller than these bytes.
    WrittenTypeSmallerThan(u64),
    /// Whether the written type implements Sized in scope, including generic bounds.
    WrittenTypeSized,
    /// Whether the pointee of a written raw pointer has at least this alignment.
    PointeeAlignmentAtLeast(u64),
    /// Whether a boxed value is a standard default with a known expected type.
    BoxDefault,
    /// Whether this assignment destination is a standard Box with a sized payload.
    SizedBox,
    /// A directly written standard empty vector macro or default call.
    EmptyVector,
    /// The standard iterator repeat function.
    StandardRepeat,
    /// A vector repetition with a capacity constructor and more than one element.
    RepeatVectorCapacity,
    /// A reference-counted constructor in the repeated argument of a vector macro.
    RepeatedReferenceCounted,
    /// A small vector literal with exclusively slice-compatible uses.
    ArrayInsteadOfVector,
    /// Whether a direct loop assigns one stable Copy value to each array element.
    ManualSliceFill,
    /// The original collection and the collected drain have equal standard types.
    SameDrainCollection,
    /// Whether an iterator clone or copy collects a direct standard slice into a matching Vec.
    SliceVecCollect,
    /// Whether a discarded drain call covers the same resolved standard collection.
    ClearWithDrain,
    /// Whether dropping this expression's value is what `must_use` forbids.
    MustUse,
    /// The statement value's type independently requires use.
    MustUseType,
    /// Whether the written calls in a standard thread-local initializer are const.
    ThreadLocalConstCalls(Span),
    /// The called function independently requires use of its result.
    MustUseFunction,
    /// Whether a `clone` call is `Clone::clone` on a `Copy` value.
    CopyClone,
    /// Whether standard Option or Iterator cloned copies a Copy referent.
    ClonedCopyItem,
    NeedlessBorrow,
    /// Whether a direct borrow of a standard String temporary satisfies one standard AsRef bound.
    TemporaryGenericBorrow,
    /// Whether a written clone method receiver is a standard reference-counted pointer.
    CloneOnRefPtr,
    /// Resolve both implicit cloning and the more specific Cow conversion.
    CloneConversion,
    /// Whether a direct clone assignment has explicit reuse support and independent inputs.
    AssigningClone,
    DefaultTraitAccess,
    DefaultFieldUpdate,
    /// Whether the written zero-argument call is equivalent to the type's Default method.
    DefaultEquivalentConstructor,
    /// Whether a written empty string or slice has a shared borrowed type with an empty default.
    DefaultEquivalentBorrow,
    BorrowDerefRef,
    ExplicitAutoDeref,
    /// Whether a written call resolves to the standard Deref or DerefMut method.
    DerefMethod,
    UntypedLet,
    PanicInResult,
    FloatLoop,
    InstantElapsed,
    ForgottenValue,
    MissingTraitMethods,
    ComparisonChain,
    FullDrain,
    SingleCallFn,
    UnusedPeekable,
    SameNameMethod,
    SingleIterator,
    EmptyIterator,
    StrToString,
    UnwrapInResult,
    ResultAssertion,
    TryErr,
    UnnecessaryToOwned,
    ClonedRefToSliceRefs,
    ForwardingClosure,
    ClippyForwardingClosure,
    MethodForwardingClosure,
    /// Literal spans with proven numeric fallback in an independent context.
    NumericFallback,
    /// Name of a concrete multi-integer C record accessed by a standard volatile operation.
    VolatileRecord,
    /// The iterator yields standard Options and the callback tests that exact item.
    IteratorFilterSome,
    /// The iterator yields standard Results and the callback tests that exact item.
    IteratorFilterOk,
    /// Common primitive integer cast target of every resolved local use, or Holds(false).
    IntegerCastTarget,
    /// Unsuffixed i32 and f64 closure output literals under Clippy's heuristic.
    ClippyClosureOutputs,
    AssertionDivisions,
    /// Mutable argument or receiver adjustments inside a core debug assertion.
    DebugAssertionMutation,
    AssertionEmptiness,
    CollectionUse(CollectionUse),
    /// Whether an immediate collection consumer preserves iterator semantics.
    NeedlessCollect(NeedlessCollect),
    OrdMinMax,
    PrimitiveIntegerBound,
    PartialEqualityMethod,
    /// Whether a written core map chain admits a direct fallback.
    IgnoredErrors,
    MapFallback,
    MacroMapFallback(MapFallbackForm),
    IteratorMap(IteratorMap),
    /// A specific standard item used by a written expression.
    StandardItem(StandardItem),
    /// Whether a written conversion receiver and comparison operand support PartialEq.
    OrderedProjection(Span),
    SliceBytes,
    ProjectedBorrow(Span),
    OwnedComparison(Span),
    /// Whether two expression types are identical after inference.
    SameType(Span),
    /// Whether two directly written types resolve to the same concrete type.
    SameWrittenType(Span),
    /// Accept an unadjusted argument or a reborrow matching the inferred payload type.
    UnadjustedOrSamePayload(Span),
    /// Does the written path resolve to a direct member of the module imported by this glob?
    GlobMember(Span),
    /// Whether two expression types have equal referents and the first has no fewer references.
    SameReferent(Span),
    /// Whether two written paths resolve to the same local binding.
    SameLocal(Span),
    /// Whether a direct dereference or shared reborrow uses only built-in dereferences.
    EagerDeref,
    /// Whether a written expression has a known type and no implicit adjustment.
    UnadjustedExpression,
    /// Whether mapping this call preserves the type of its inferred return value.
    UnadjustedMapCall,
    /// Whether the single argument is unadjusted and the function can be passed to Option::map.
    MapFunctionItem,
    LiteralExtraction,
    PanickingExtraction,
    BuiltinOptionEnv,
    DebugDiscardedVariant,
    StandardDefaultFallback,
    /// Whether a core conversion call or mapping has identical input and output types.
    IdentityConversion,
    /// Duplicate resolved traits inside one written type-bound list.
    TraitBoundDuplicates,
    /// Does the other written bound resolve to this trait with the same Item equality?
    RepeatedTraitBound(Span),
    /// Whether a directly written fallback contains a non-const call without closure-changing control flow.
    EagerFallback,
    /// Whether removing an identity IntoIterator call preserves the receiver's use.
    /// Whether a core constructor wraps a question-mark operand of exactly the same type.
    OptionIfLetExtraction,
    ResultIfLetPropagation,
    NeedlessQuestionMark,
    IteratorIdentity,
    /// Whether a directly written iterator site meets a rule's semantic guards.
    IteratorCheck(IteratorCheck),
    /// Whether a binding is a local parameter whose uses are visible in source.
    Parameter,
    /// Whether a by-value parameter, asked at its binding, is only borrowed.
    ByValue,
    /// Whether a private synchronous `&mut Vec` parameter is only shared-read.
    NeedlessMutableVecReference,
    UnderscoreItemUse,
    UnusedInertBinding,
    RecordFields,
    /// Whether a written path reads a single-underscore local binding.
    UnderscoreBindingUse,
    /// Whether a single-value let pattern supports direct equality in this context.
    PatternEquality,
    /// Stabilization of a resolved standard item at this use.
    Stability,
    /// Whether the first adjustment for a written pattern is a reference.
    PatternAdjustment,
    /// Whether the function named here is exported and only computes a result.
    MustUseCandidate,
    /// Whether the declared type implements the standard Error trait.
    ImplementsError,
    /// Shared receiver depth and specialization for a standard ToString call.
    StringReference,
    BorrowedComparison(Span),
    SwapVector,
    IterWithoutIntoIter,
    SwapRecord,
    /// Whether a struct or enum is reachable through public names outside its crate.
    ExportedAdt,
    /// Whether both the trait and implementing type are exported.
    ExportedTraitMethod,
    /// Whether a function is reachable through public names outside its crate.
    ExportedFunction,
    /// Whether this written return type resolves to the standard Result.
    ResultReturn,
    PanicAny,
    /// Whether a call is the standard `drop` of a `Copy` value.
    DropsCopy,
    /// Whether standard drop or drop_in_place receives a reference.
    DropsReference,
    /// Whether standard forget receives a non-reference Copy value.
    ForgetsCopy,
    /// Whether standard forget receives a reference.
    ForgetsReference,
    /// Whether a resolved expression has drop glue, when its written type is supported.
    NeedsDrop,
    OrderedDrop,
    LegacyNumeric,
    /// Whether the unadjusted expression type implements Copy.
    CopyValue,
    /// Can the branch consume this Option or Result scrutinee?
    MovableFallbackInput(Span),
    /// Whether a standard Box::new allocation is implicitly borrowed outside Box.
    UnusedAllocation,
    /// Whether a simple local standard collection is only modified and never read.
    CollectionWriteOnly,
    /// Whether a written standard map type has a zero-sized value.
    ZeroSizedMapValue,
    /// Whether a local nongeneric struct key has a direct standard mutable field.
    MutableKeyFields,
    /// A local Result alias whose error layout reaches the byte threshold.
    LargeResultAlias(u64),
    /// The sizes of an enum's variants.
    VariantSizes,
    /// Whether a written compound guard proves a subsequent Result unwrap succeeds.
    CompoundResultUnwrap,
    /// Collection type and written bounds of a direct index expression.
    Indexing,
    /// Whether a full-range shared borrow preserves the base slice type.
    SharedSlice,
    /// Where the mergeable arms of a `match` are reported.
    SameArms,
    /// Whether written match tails share bindings and have no ordered arm-local drop.
    SharedMatchTail,
    SharedIfBranches,
    EquivalentIfBranches,
    Wildcard,
    MissingFields,
    LifetimeFreeTrait,
    CompleteUpdate,
    SameRecordSource,
    SliceDeref,
    /// Whether this operator resolved to a trait method.
    Operator,
    /// Whether both path operands resolve to the same value with a primitive operator.
    EqualWrittenOperands,
    BorrowInteriorMutableConst,
    /// Whether the resolved standard predicate and its arguments admit a direct inverse.
    NegatablePredicate,
    /// Whether an expression has the primitive boolean type before adjustments.
    Boolean,
    /// A visible local declarative macro expands directly to a Boolean call.
    LocalBooleanCall,
    /// Whether a written expression evaluates to the specified constant boolean.
    BooleanConstant(bool),
    /// Whether the braced pattern names an accessible unit enum variant.
    UnitVariantPattern,
    /// Whether the tuple-style constructor may be used in an irrefutable binding.
    InfallibleTuplePattern,
    /// Whether the written pattern binds or discards each component without tests.
    IrrefutableBindingPattern,
    WrittenIdentifierBinding,
    FloatAccuracy(FloatAccuracy),
    FloatPower,
    FloatMulAdd,
    FloatAbs,
    FloatAngle,
    FloatLogBase,
    FloatLogDivision,
    /// The other bound that directly implies this written trait bound.
    ImpliedBy,
    /// Bang token spans for resolved standard matches invocations.
    MatchesCalls,
    FloatClamp(FloatClamp),
    FloatPowiAddend,
    RenamedTraitParameter,
    /// Whether a tail expression has the unit type before coercions.
    Unit,
    UnitMapCallback,
    /// Whether a standard Result expression has unit as its success type.
    ResultUnit,
    /// Whether the written initializer has no calls with a borrowing output.
    NonBorrowingCallOutputs,
    /// Whether a written local annotation duplicates a concrete initializer type.
    RedundantTypeAnnotation,
    /// Whether replacing a written match with its scrutinee preserves the type.
    IdentityMatch,
    /// A standard string type, method or constructor needed by a written call.
    StringFact(StringFact),
    /// Whether a written string or byte string receiver is empty after immutable local initializers.
    StringEmptiness,
    PointerCheck(PointerCheck),
    /// Whether a written pattern or constructor names the specified sysroot variant.
    StandardVariant(StandardVariant),
    RedundantMatchesPattern(MatchesPattern),
    /// Whether the scrutinee has a known type without a non-exhaustive declaration.
    ExhaustiveType,
    GuardedMacroUnwrap(Span),
    PanickingMacroUnwrap(Span),
    BorrowedUnwrap,
    DirectGuardedExtraction,
    MismatchedBitWidth,
    /// Primitive target type of a standard From call whose argument is standard NonZero::get.
    NonZeroConversion,
    RedundantOwnedClone,
    /// Type parameter names declared by the resolved ADT at a written impl target.
    AdtTypeParameterNames,
    ManualBitWidth,
    ManualMemcpy,
    InfiniteLoop,
    /// Whether a resolved macro diverges. Hidden loop transfers are unknown.
    LoopMacro,
    UseSelfPattern,
    UseSelfSignatureType,
    /// Whether a trait impl declaration can name its receiver as Self.
    UseSelfTraitDeclaration,
    /// Whether a written expression qualifier denotes the enclosing impl type.
    UseSelfExpression,
    /// Whether a recursive field names the enclosing ADT with unchanged arguments.
    UseSelfRecursiveType,
    /// Verify a direct single-collection index in a bounded loop.
    BoundedRangeIndex,
    AsciiReceiver,
    AsciiComparison,
    MapOr,
    EquivalentSortKeys,
    /// The lookup key is a non-Copy local referenced in both arms.
    ReusedNonCopyKey,
    /// Whether a boxed assignment can reuse the destination through clone_from.
    BoxedClone,
    /// A written dbg argument and its enclosing print macro both resolve to std.
    PrintDbg,
    /// Whether an initialized String is assigned a clone of standard format output.
    FormatClone,
    /// Defining sysroot crate and canonical path for a direct std reexport.
    StdReexport,
    /// Whether the call also accepts the inclusive range argument.
    InclusiveRangeArgument,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FutureCheck {
    Expression,
    FunctionReturn,
    WakeImplementation,
    WakerClone,
}

/// Semantic conditions on a written trait implementation.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ImplementationCheck {
    IntoIterWithoutIter,
    CopyIterator,
    CloneOnCopy,
    PartialOrdOnOrd,
    PartialOrdBodyEdit,
    DerivedOrd,
    ManualOrd,
    DerivedHash,
    DirectToString,
    InherentToString,
    InherentToStringShadowDisplay,
    FormattingTrait(FormattingTrait),
    DirectInto,
    InfallibleTryFrom,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum IteratorCheck {
    Next,
    SkipZero,
    StepByZero,
    NthZero,
    SkipNext,
    CollectionNth,
    FilterNext,
    WhileLet,
    WhileLetEdit,
    UnboundedRange,
    RedundantClonedItems,
    RedundantClonedCallback,
    SliceIteratorNext,
    ReverseNext,
    DoubleEndedLast,
    ByRefPeekablePeek,
    SkipWhileNext,
    ExplicitIterLoop { allow_long_arrays: bool },
    ExplicitIntoIterLoop,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ReceiverAdjustment {
    None,
    Borrow,
    BorrowMut,
    Reborrow,
    ReborrowMut,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum IteratorMap {
    FilterMapIdentity,
    FlatMapIdentity,
    MapFlatten,
    UnnecessaryOptionMap,
    FilterMapBoolThen,
    MapAllAnyIdentity,
    MapClone,
    UnusedEnumerateIndex,
    InfiniteConsumer,
    KeyValueMap,
    UnnecessaryFold,
    CollectionCount,
    EagerClone,
    PredicateMap,
    BorrowedIntoIter,
    ShadowedArrayIntoIter,
    ShadowedBoxedSliceIntoIter,
    OutOfBounds,
    SearchIsSome,
    MapIdentity,
    LinesFilterMapOk,
    SuspiciousMap,
    ManualTryFold,
    ResultFilterMap,
    ManualFlatten,
    InspectForEach,
    ManualInspect,
    NeedlessForEach,
    StringSearch,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum StandardItem {
    BoolThen,
    BoolThenSome,
    IntegerNextMultipleOf,
    OptionSome,
    OptionSomeBooleanMacro,
    OptionNone,
    ResultOk,
    ResultOkBooleanMacro,
    ResultErr,
    OptionIsSome,
    OptionIsNone,
    OptionMap,
    OptionMapOr,
    OptionAndThen,
    OptionUnwrap,
    OptionUnwrapUnchecked,
    ResultIsOk,
    ResultIsErr,
    ResultUnwrap,
    ResultUnwrapErr,
    ResultUnwrapUnchecked,
    IteratorMethod,
    SliceIsSortedByKey,
    Identity,
    MemoryReplace,
    MemorySwap,
    MemoryUninitialized,
    MemoryZeroed,
    MaybeUninitUninit,
    AssumeInit,
    VecSetLen,
    VecNew,
    VecCapacity,
    VecReserve,
    BoxNew,
    DefaultMethod,
    TryFrom,
    TryInto,
    Into,
    SizeOf,
    IntegerSizeOf,
    OptionAsDeref,
    OptionAsDerefMut,
    DerefProjection,
    OptionTake,
    SliceFromRef,
    AsRef,
    AsMut,
    StringNew,
    StringFrom,
    ToOwned,
    ToString,
    ComparisonMin,
    ComparisonMax,
    ProcessExit,
    MemoryDrop,
    MemoryForget,
    BuildHasherMethod,
    HashMethod,
    HasherFinish,
    CloneMethod,
}

/// Type and definition evidence for written standard file and I/O calls.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FileIo {
    UnixMode,
    SeekFromCurrent,
    SeekToStart,
    UnbufferedBytes,
    Amount,
    MainSeparator,
    ReadLineParse,
}

/// A narrow semantic decision about a directly written pointer or size operation.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PointerCheck {
    NullComparison,
    PointerEquality,
    AnyPointerOperand,
    AsmMacroInput,
    OffsetCast,
    PointerOffsetLiteral,
    ZeroSizedOffset,
    RawSliceCast,
    ReferenceSize,
    ByteCount,
    PointeeTransmute,
    UnsoundCollectionTransmute,
    EagerTransmute,
    WrongTransmute,
    UselessTransmute,
    MissingTransmuteAnnotations,
    TransmuteIntToNonZero,
    TransmuteIntToBool,
    SliceElementSizeTransmute,
    NullReferenceTransmute,
    NullFunctionTransmute,
    PointerReferenceTransmute,
    RawPointerPairTransmute,
    ReferencePairTransmute,
    BytesStringTransmute,
    PointerCastTransmute,
    PointerDerivedSwap,
    /// Whether a written raw pointer cast preserves mutability and pointee identity.
    RedundantCast,
    /// Whether a written raw pointer cast changes only constness with identical pointees.
    PointerConstnessCast,
    NullPointerConstnessCast,
    RawPointerOperand,
    /// Mutability of an original reference, unavailable for non-reference operands.
    MutableReferenceOperand,
    /// A function path, excluding closures and function pointers.
    FunctionItemOperand,
    WrittenReferenceCast,
    ImplicitRawBorrow,
    /// Whether distinct raw pointer types preserve mutability and the target pointee is Sized.
    SameMutabilityCast,
    /// Whether a standard collection's shared `as_ptr` result is cast to a mutable raw pointer.
    StandardAsPtrCastMut,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum StandardVariant {
    OptionSome,
    OptionNone,
    ResultOk,
    ResultErr,
    PollReady,
    PollPending,
    IpV4,
    IpV6,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MatchesPattern {
    Boolean,
    Variant(StandardVariant),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ask {
    pub span: Span,
    pub want: Want,
}

/// What could make a rule report something from inside an expansion.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Targets {
    /// Names that matter where a macro definition or its caller spells them.
    pub names: BTreeSet<String>,
    /// Macros whose direct invocation is a finding.
    pub invoked: BTreeSet<String>,
    /// Paths of functions, macros and types a configuration lists.
    #[serde(default)]
    pub listed: BTreeSet<String>,
    /// Methods of the unwrap family that the caller writes.
    pub unwraps: bool,
    /// Float cast evidence from local macro templates.
    #[serde(default)]
    pub template_casts: bool,
    /// Written field and binding names in local declarative templates.
    #[serde(default)]
    pub template_fields: bool,
    /// Arithmetic operators in local declarative macro templates.
    #[serde(default)]
    pub template_arithmetic: bool,
    /// Exact written macro calls whose same-file literal result is requested.
    #[serde(default)]
    pub literal_macros: BTreeSet<Span>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Query {
    pub unit: Unit,
    pub path: PathBuf,
    pub digest: blake3::Hash,
    pub targets: Targets,
    pub asks: Vec<Ask>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Response {
    Facts { facts: Vec<Fact> },
    Unavailable { gap: Gap },
}

/// Why nothing can be said about a whole file.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Gap {
    InvalidRequest,
    OutsideWorkspace,
    Missing,
    Excluded,
    Detached,
    Ambiguous,
    Changed,
    Syntax,
    /// The worker failed while answering.
    Failed,
}

/// Why one question has no answer.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    NoNode,
    Unresolved,
    UnknownType,
    /// No value proof is available for this constant use.
    UnknownConstValue,
    /// The literal's expected type or downstream constraints cannot be ruled out.
    UnknownNumericOrigin,
    /// A named pattern has no supported integer value.
    UnknownPatternValue,
    /// A fieldless enum discriminant could not be determined.
    UnknownDiscriminant,
    InvalidLiteral,
    /// A field's size could not be computed.
    UnknownLayout,
    /// An attribute or macro could introduce a read absent from the source.
    OpaqueParameterUse,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Fact {
    pub ask: Ask,
    pub provenance: Provenance,
    pub answer: Answer,
}

/// Mutating calls mapped to assertion operands and calls whose mutability is unresolved.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DebugAssertionMutations {
    pub calls: Vec<Span>,
    pub unresolved: Vec<Span>,
}

/// Where the code a fact speaks about was written.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    Source,
    Expansion {
        invocation: Span,
        definition: String,
        depth: u8,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CloneEffect {
    Neither,
    ClonesCow,
    ImplicitClone,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Wildcard {
    None,
    Single { start: u32 },
    MultipleOrOpen { start: u32 },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ManualPopIf {
    Vec,
    VecDequeBack,
    VecDequeFront,
    BinaryHeap,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RangeIndexUse {
    #[default]
    SingleAxis,
    /// Full read-only traversal of a named or tuple-field array.
    FullArrayRead,
    MultipleAxes,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FloatClamp {
    Branch { lower: Span, upper: Span },
    Calls,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClampOrder {
    Increasing,
    Equal,
    Rejected,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AsciiReceiver {
    pub scalar: AsciiScalar,
    pub inferred_parameter: Option<(Span, Vec<ReferenceKind>)>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MapOr {
    Option,
    Result,
    ComparableOption,
    ComparableResult,
}

/// How a standard ASCII conversion receiver is passed on the right.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AsciiArgument {
    Direct,
    Borrow,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum AsciiScalar {
    Character,
    Byte,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReferenceKind {
    Shared,
    Mutable,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WrappedPointer {
    pub projection: String,
    pub source: String,
    pub target: String,
    pub reference: ReferenceKind,
    pub conversion: PointerConversion,
}
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum PointerConversion {
    Direct,
    Cast(String),
    Sized {
        pointee: String,
        regions: PointerRegions,
    },
    WideWithRegions(String),
}
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum PointerRegions {
    Erased,
    Absent,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StringReference {
    pub depth: usize,
    pub kind: StringKind,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StringKind {
    Str,
    String,
    CowStr,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonEdit {
    Direct,
    Dereference,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RecordFields {
    CompleteStruct,
    CompleteOther,
    Required,
    Missing(Vec<String>),
    MissingWithRest(Vec<String>),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AnyBorrow {
    Shared,
    MutableToShared,
    Mutable,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UndefinedLayout {
    From(String),
    Into(String),
    Both { from: String, to: String },
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StableSince {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub const_call: bool,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    MacroStability(Vec<(Span, StableSince)>),
    StableSince(Option<StableSince>),
    UndefinedLayout(Option<UndefinedLayout>),
    AnyBorrow(Option<AnyBorrow>),
    RecordFields(RecordFields),
    StringReference(Option<StringReference>),
    BorrowedComparison(Option<ComparisonEdit>),
    ForgottenValue(Option<DropKind>),
    MissingTraitMethods(Vec<ProvidedMethod>),
    FullDrain(Option<DrainSequence>),
    UnwrapInResult(Option<ReturnContainer>),
    TryErr(Option<ErrorReturn>),
    DerefMethod(Option<DerefAdjustment>),
    SliceDeref(Option<SliceDeref>),
    MutexAtomicType(Option<MutexAtomicType>),
    VolatileRecord(String),
    DefaultMethod(DefaultMethod),
    SliceBytes(Option<SliceBytes>),
    ProjectedBorrow(BorrowProjection),
    WrappedPointer(Box<WrappedPointer>),
    Type(Type),
    /// Declared type parameter names in their source declaration order.
    AdtTypeParameterNames(Vec<String>),
    Definition(Definition),
    ManualPopIf(Option<ManualPopIf>),
    FloatPower(PowerFindings),
    FloatClamp(ClampOrder),
    Constant(Constant),
    UnsignedOperands(Option<UnsignedOperands>),
    Indexing(Option<Indexing>),
    Expansion(Expansion),
    /// The listed path it resolves to, if any.
    Listed(Option<String>),
    Holds(bool),
    IndexRefutableSlice(Option<IndexRefutableSliceEvidence>),
    FloatComparison(FloatComparison),
    FloatConstValue(FloatConstValue),
    ReceiverAdjustment(Option<ReceiverAdjustment>),
    AsciiReceiver(Option<AsciiReceiver>),
    AsciiComparison(Option<AsciiArgument>),
    MapOr(Option<MapOr>),
    BoundedRangeIndex {
        binding: String,
        collection: String,
        #[serde(default)]
        index_use: RangeIndexUse,
    },
    SharedIf(SharedIf),
    /// Which wildcard rule applies at the final arm, if any.
    Wildcard(Wildcard),
    CloneEffect(CloneEffect),
    ClonedCopyItem(Option<ClonedCopyItem>),
    /// Byte offsets in the queried source.
    Offsets(Vec<u32>),
    /// Verified byte ranges in the queried source.
    Spans(Vec<Span>),
    /// Number of operations resolved inside one written unsafe block.
    UnsafeOperations(usize),
    /// Number of implemented traits declaring this inherent method name.
    TraitMethodConflicts(usize),
    DebugAssertionMutations(DebugAssertionMutations),
    /// Bytes, largest first.
    Sizes(Vec<u64>),
    EnumCast(EnumCastEvidence),
    DisplayReceiver(DisplayReceiver),
    /// An unadjusted receiver provides the iterator required by a generic argument.
    IteratorArgument,
    Unavailable(Reason),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClonedCopyItem {
    Iterator,
    Option,
}

/// Atomic type that can replace a standard mutex's primitive payload.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MutexAtomicType {
    Bool,
    Pointer,
    Usize,
    Isize,
    U8,
    U16,
    U32,
    U64,
    I8,
    I16,
    I32,
    I64,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DefaultMethod {
    Insert,
    InsertWith,
    Unwrap,
    UnwrapElse,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum BorrowProjection {
    Plain,
    ExplicitDeref,
    DelayedDeref,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SharedIf {
    None,
    Prefix,
    Suffix(Span),
    Both,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PowerFindings {
    pub base: Option<PowerBase>,
    pub exponent: Option<PowerExponent>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PowerBase {
    Two,
    Euler,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PowerExponent {
    SquareRoot,
    CubeRoot,
    Integer,
}

/// Whether formatting can use the original receiver or needs a borrow or dereference.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DisplayReceiver {
    Direct,
    Adjusted,
    Unsupported,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EnumCastEvidence {
    Unsupported,
    Widths {
        required: u32,
        target: EnumCastTarget,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EnumCastTarget {
    Fixed(u32),
    PointerFromFixed,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Constant {
    Integer(#[serde(with = "text")] i128),
    /// Not a compile-time value.
    Runtime,
    /// It may be one, its value is not established.
    Unknown,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FloatConstValue {
    NotConstant,
    Other,
    Zero,
    Infinite,
    NonzeroFinite,
    NonzeroF32Array(usize),
    NonzeroF64Array(usize),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FloatComparison {
    Scalar,
    Array,
    Excluded,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexRefutableSliceEvidence {
    pub needs_ref: bool,
    pub uses: Vec<IndexRefutableSliceUse>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexRefutableSliceUse {
    pub index: u64,
    pub range: Span,
}

/// Internally tagged replies are buffered, which has no 128-bit integers.
mod text {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<T: std::fmt::Display, S: Serializer>(
        value: &T,
        out: S,
    ) -> Result<S::Ok, S::Error> {
        out.collect_str(value)
    }

    pub fn deserialize<'de, T: std::str::FromStr, D: Deserializer<'de>>(
        input: D,
    ) -> Result<T, D::Error>
    where
        T::Err: std::fmt::Display,
    {
        String::deserialize(input)?
            .parse()
            .map_err(D::Error::custom)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Type {
    /// A builtin integer by name.
    Integer(String),
    Float(String),
    Adt {
        origin: Origin,
        path: String,
        arguments: Vec<Type>,
    },
    Reference(Box<Type>),
    Never,
    /// An enum without variants.
    EmptyEnum,
    /// A known type no rule distinguishes yet.
    Other,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Definition {
    /// An associated function, keyed by the implementation that provides it.
    Method {
        owner: Owner,
        name: String,
    },
    Item(Item),
    /// A macro, by the crate that defines it and its path there.
    Macro {
        origin: Origin,
        path: String,
        /// Configured export resolving to the same macro as the canonical path.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        listed: Option<String>,
    },
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Expansion {
    /// The invocation itself first, then what its expansion invokes.
    pub sites: Vec<Site>,
    #[serde(default)]
    pub casts: Vec<TemplateCast>,
    #[serde(default)]
    pub fields: Vec<TemplateField>,
    #[serde(default)]
    pub arithmetic: Vec<TemplateArithmetic>,
    /// A selected same-file declarative invocation that expands to one integer literal.
    #[serde(default)]
    pub integer_literals: Vec<TemplateIntegerLiteral>,
    pub unexpanded: Vec<Unexpanded>,
    /// Not expanded because nothing inside can reach a rule.
    pub pruned: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TemplateIntegerLiteral {
    pub at: Span,
    #[serde(with = "integer_text")]
    pub magnitude: u128,
}

mod integer_text {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &u128, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&value.to_string())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u128, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

/// Typed operands for a runtime arithmetic operation supplied by a local macro template.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TemplateArithmetic {
    pub op: TemplateArithmeticOp,
    pub left: Type,
    pub right: Type,
    pub left_constant: Result<Constant, Reason>,
    pub right_constant: Result<Constant, Reason>,
    pub overloaded: bool,
    pub constant_context: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TemplateArithmeticOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

/// A bare field initializer with all three tokens from a single macro definition.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TemplateField {
    pub at: Span,
    pub name: String,
    pub binding: String,
}

/// A cast with a verified source span inside a template in the queried file.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TemplateCast {
    pub constant: bool,
    pub sign_loss: Result<bool, Reason>,
    pub at: Span,
    pub source: Type,
    pub target: Type,
}

/// A place in a file other than the queried one.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Location {
    pub path: PathBuf,
    pub line: usize,
    pub column: usize,
}

/// Where a reader sees an expanded call, and who wrote its tokens.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Written {
    /// By the caller: the span is the code itself.
    Caller,
    /// By a macro definition: the span is the invocation.
    Macro,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Site {
    pub at: Span,
    pub written: Written,
    pub provenance: Provenance,
    pub definition: Definition,
    /// The type of a method call's receiver.
    pub receiver: Option<Type>,
    /// Where a definition wrote a macro invocation that a rule may report.
    pub defined_at: Option<Location>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Unexpanded {
    pub name: String,
    pub reason: Skipped,
}

/// Why the inside of a macro invocation was not examined.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Skipped {
    Unresolved,
    Failed,
    TooDeep,
    TooLarge,
    Cycle,
    /// Derive, attribute and procedural macros are not executed.
    ProcMacro,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Owner {
    Inherent {
        origin: Origin,
        path: String,
    },
    Trait,
    /// A primitive integer implementation of a supported core operator trait.
    CoreIntegerOperator,
    NonAdt,
    Unnamed,
    /// A function outside any implementation.
    Free,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    /// A data type, constant, static, variant or function.
    Value,
    /// The inherent EPSILON constant of a sysroot float primitive.
    PrimitiveFloatEpsilon,
    Other,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Builtin,
    Local,
    Dependency,
}

/// The facts of one file in one compilation, looked up by question.
#[derive(Debug, Default)]
pub struct Facts(BTreeMap<Ask, Fact>);

impl FromIterator<Fact> for Facts {
    fn from_iter<I: IntoIterator<Item = Fact>>(facts: I) -> Self {
        Self(facts.into_iter().map(|fact| (fact.ask, fact)).collect())
    }
}

impl Facts {
    #[must_use]
    pub fn into_vec(self) -> Vec<Fact> {
        self.0.into_values().collect()
    }

    #[must_use]
    pub fn answer(&self, span: Span, want: Want) -> Option<&Answer> {
        self.0.get(&Ask { span, want }).map(|fact| &fact.answer)
    }

    #[must_use]
    pub fn type_of(&self, span: Span) -> Option<&Type> {
        match self.answer(span, Want::Type)? {
            Answer::Type(value) => Some(value),
            Answer::Definition(_)
            | Answer::AdtTypeParameterNames(_)
            | Answer::StringReference(_)
            | Answer::BorrowedComparison(_)
            | Answer::ForgottenValue(_)
            | Answer::RecordFields(_)
            | Answer::MissingTraitMethods(_)
            | Answer::FullDrain(_)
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
            | Answer::SharedIf(_)
            | Answer::Holds(_)
            | Answer::IndexRefutableSlice(_)
            | Answer::FloatComparison(_)
            | Answer::FloatConstValue(_)
            | Answer::ReceiverAdjustment(_)
            | Answer::Wildcard(_)
            | Answer::CloneEffect(_)
            | Answer::ClonedCopyItem(_)
            | Answer::DerefMethod(_)
            | Answer::UnwrapInResult(_)
            | Answer::TryErr(_)
            | Answer::Offsets(_)
            | Answer::Spans(_)
            | Answer::TraitMethodConflicts(_)
            | Answer::UnsafeOperations(_)
            | Answer::DebugAssertionMutations(_)
            | Answer::IteratorArgument
            | Answer::DisplayReceiver(_)
            | Answer::EnumCast(_)
            | Answer::VolatileRecord(_)
            | Answer::DefaultMethod(_)
            | Answer::SliceBytes(_)
            | Answer::ProjectedBorrow(_)
            | Answer::WrappedPointer(_)
            | Answer::FloatClamp(_)
            | Answer::FloatPower(_)
            | Answer::Sizes(_)
            | Answer::MapOr(_)
            | Answer::AsciiComparison(_)
            | Answer::AsciiReceiver(_)
            | Answer::BoundedRangeIndex { .. }
            | Answer::SliceDeref(_)
            | Answer::MutexAtomicType(_)
            | Answer::Unavailable(_) => None,
        }
    }

    #[must_use]
    pub fn definition(&self, span: Span) -> Option<&Definition> {
        match self.answer(span, Want::Definition)? {
            Answer::Definition(value) => Some(value),
            Answer::ManualPopIf(_)
            | Answer::Type(_)
            | Answer::AdtTypeParameterNames(_)
            | Answer::StringReference(_)
            | Answer::BorrowedComparison(_)
            | Answer::ForgottenValue(_)
            | Answer::RecordFields(_)
            | Answer::MissingTraitMethods(_)
            | Answer::FullDrain(_)
            | Answer::Constant(_)
            | Answer::UnsignedOperands(_)
            | Answer::Indexing(_)
            | Answer::Expansion(_)
            | Answer::MacroStability(_)
            | Answer::StableSince(_)
            | Answer::UndefinedLayout(_)
            | Answer::AnyBorrow(_)
            | Answer::Listed(_)
            | Answer::SharedIf(_)
            | Answer::Holds(_)
            | Answer::IndexRefutableSlice(_)
            | Answer::FloatComparison(_)
            | Answer::FloatConstValue(_)
            | Answer::ReceiverAdjustment(_)
            | Answer::Wildcard(_)
            | Answer::CloneEffect(_)
            | Answer::ClonedCopyItem(_)
            | Answer::DerefMethod(_)
            | Answer::UnwrapInResult(_)
            | Answer::TryErr(_)
            | Answer::Offsets(_)
            | Answer::Spans(_)
            | Answer::TraitMethodConflicts(_)
            | Answer::UnsafeOperations(_)
            | Answer::DebugAssertionMutations(_)
            | Answer::IteratorArgument
            | Answer::DisplayReceiver(_)
            | Answer::EnumCast(_)
            | Answer::VolatileRecord(_)
            | Answer::DefaultMethod(_)
            | Answer::SliceBytes(_)
            | Answer::ProjectedBorrow(_)
            | Answer::WrappedPointer(_)
            | Answer::FloatClamp(_)
            | Answer::FloatPower(_)
            | Answer::Sizes(_)
            | Answer::MapOr(_)
            | Answer::AsciiComparison(_)
            | Answer::AsciiReceiver(_)
            | Answer::BoundedRangeIndex { .. }
            | Answer::SliceDeref(_)
            | Answer::MutexAtomicType(_)
            | Answer::Unavailable(_) => None,
        }
    }

    #[must_use]
    pub fn expansion(&self, span: Span) -> Option<&Expansion> {
        match self.answer(span, Want::Expansion)? {
            Answer::Expansion(value) => Some(value),
            Answer::Type(_)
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
            | Answer::MacroStability(_)
            | Answer::StableSince(_)
            | Answer::UndefinedLayout(_)
            | Answer::AnyBorrow(_)
            | Answer::Listed(_)
            | Answer::SharedIf(_)
            | Answer::Holds(_)
            | Answer::IndexRefutableSlice(_)
            | Answer::FloatComparison(_)
            | Answer::FloatConstValue(_)
            | Answer::ReceiverAdjustment(_)
            | Answer::Wildcard(_)
            | Answer::CloneEffect(_)
            | Answer::ClonedCopyItem(_)
            | Answer::DerefMethod(_)
            | Answer::UnwrapInResult(_)
            | Answer::TryErr(_)
            | Answer::Offsets(_)
            | Answer::Spans(_)
            | Answer::TraitMethodConflicts(_)
            | Answer::UnsafeOperations(_)
            | Answer::DebugAssertionMutations(_)
            | Answer::IteratorArgument
            | Answer::DisplayReceiver(_)
            | Answer::EnumCast(_)
            | Answer::VolatileRecord(_)
            | Answer::DefaultMethod(_)
            | Answer::SliceBytes(_)
            | Answer::ProjectedBorrow(_)
            | Answer::WrappedPointer(_)
            | Answer::FloatClamp(_)
            | Answer::FloatPower(_)
            | Answer::Sizes(_)
            | Answer::MapOr(_)
            | Answer::AsciiComparison(_)
            | Answer::AsciiReceiver(_)
            | Answer::BoundedRangeIndex { .. }
            | Answer::SliceDeref(_)
            | Answer::MutexAtomicType(_)
            | Answer::Unavailable(_) => None,
        }
    }

    #[must_use]
    pub fn offsets(&self, span: Span, want: Want) -> &[u32] {
        match self.answer(span, want) {
            Some(Answer::Offsets(found)) => found,
            Some(
                Answer::Spans(_)
                | Answer::TraitMethodConflicts(_)
                | Answer::UnsafeOperations(_)
                | Answer::DebugAssertionMutations(_)
                | Answer::Wildcard(_)
                | Answer::CloneEffect(_)
                | Answer::ClonedCopyItem(_)
                | Answer::DerefMethod(_)
                | Answer::UnwrapInResult(_)
                | Answer::TryErr(_)
                | Answer::Type(_)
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
                | Answer::SharedIf(_)
                | Answer::Holds(_)
                | Answer::IndexRefutableSlice(_)
                | Answer::FloatComparison(_)
                | Answer::FloatConstValue(_)
                | Answer::ReceiverAdjustment(_)
                | Answer::IteratorArgument
                | Answer::DisplayReceiver(_)
                | Answer::EnumCast(_)
                | Answer::VolatileRecord(_)
                | Answer::DefaultMethod(_)
                | Answer::SliceBytes(_)
                | Answer::ProjectedBorrow(_)
                | Answer::WrappedPointer(_)
                | Answer::FloatClamp(_)
                | Answer::FloatPower(_)
                | Answer::Sizes(_)
                | Answer::MapOr(_)
                | Answer::AsciiComparison(_)
                | Answer::AsciiReceiver(_)
                | Answer::BoundedRangeIndex { .. }
                | Answer::SliceDeref(_)
                | Answer::MutexAtomicType(_)
                | Answer::Unavailable(_),
            )
            | None => &[],
        }
    }

    #[must_use]
    pub fn sizes(&self, span: Span) -> Option<&[u64]> {
        match self.answer(span, Want::VariantSizes)? {
            Answer::Sizes(found) => Some(found),
            Answer::IteratorArgument
            | Answer::DisplayReceiver(_)
            | Answer::EnumCast(_)
            | Answer::VolatileRecord(_)
            | Answer::DefaultMethod(_)
            | Answer::SliceBytes(_)
            | Answer::ProjectedBorrow(_)
            | Answer::WrappedPointer(_)
            | Answer::FloatClamp(_)
            | Answer::FloatPower(_)
            | Answer::Type(_)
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
            | Answer::SharedIf(_)
            | Answer::Holds(_)
            | Answer::IndexRefutableSlice(_)
            | Answer::FloatComparison(_)
            | Answer::FloatConstValue(_)
            | Answer::ReceiverAdjustment(_)
            | Answer::Wildcard(_)
            | Answer::CloneEffect(_)
            | Answer::ClonedCopyItem(_)
            | Answer::DerefMethod(_)
            | Answer::UnwrapInResult(_)
            | Answer::TryErr(_)
            | Answer::Offsets(_)
            | Answer::Spans(_)
            | Answer::TraitMethodConflicts(_)
            | Answer::UnsafeOperations(_)
            | Answer::DebugAssertionMutations(_)
            | Answer::MapOr(_)
            | Answer::AsciiComparison(_)
            | Answer::AsciiReceiver(_)
            | Answer::BoundedRangeIndex { .. }
            | Answer::SliceDeref(_)
            | Answer::MutexAtomicType(_)
            | Answer::Unavailable(_) => None,
        }
    }

    /// Whether a yes-or-no question was answered with yes.
    #[must_use]
    pub fn holds(&self, span: Span, want: Want) -> bool {
        matches!(self.answer(span, want), Some(Answer::Holds(true)))
    }

    #[must_use]
    pub fn listed(&self, span: Span) -> Option<&str> {
        self.listed_for(Ask {
            span,
            want: Want::Listed,
        })
    }

    #[must_use]
    pub fn listed_for(&self, question: Ask) -> Option<&str> {
        match self.answer(question.span, question.want)? {
            Answer::Listed(path) => path.as_deref(),
            Answer::MacroStability(_)
            | Answer::StableSince(_)
            | Answer::UndefinedLayout(_)
            | Answer::AnyBorrow(_) => None,
            Answer::Type(_)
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
            | Answer::SharedIf(_)
            | Answer::Holds(_)
            | Answer::IndexRefutableSlice(_)
            | Answer::FloatComparison(_)
            | Answer::FloatConstValue(_)
            | Answer::ReceiverAdjustment(_)
            | Answer::Wildcard(_)
            | Answer::CloneEffect(_)
            | Answer::ClonedCopyItem(_)
            | Answer::DerefMethod(_)
            | Answer::UnwrapInResult(_)
            | Answer::TryErr(_)
            | Answer::Offsets(_)
            | Answer::Spans(_)
            | Answer::TraitMethodConflicts(_)
            | Answer::UnsafeOperations(_)
            | Answer::DebugAssertionMutations(_)
            | Answer::IteratorArgument
            | Answer::DisplayReceiver(_)
            | Answer::EnumCast(_)
            | Answer::VolatileRecord(_)
            | Answer::DefaultMethod(_)
            | Answer::SliceBytes(_)
            | Answer::ProjectedBorrow(_)
            | Answer::WrappedPointer(_)
            | Answer::FloatClamp(_)
            | Answer::FloatPower(_)
            | Answer::Sizes(_)
            | Answer::MapOr(_)
            | Answer::AsciiComparison(_)
            | Answer::AsciiReceiver(_)
            | Answer::BoundedRangeIndex { .. }
            | Answer::SliceDeref(_)
            | Answer::MutexAtomicType(_)
            | Answer::Unavailable(_) => None,
        }
    }

    #[must_use]
    pub fn constant(&self, span: Span) -> Option<Constant> {
        match self.answer(span, Want::Constant)? {
            Answer::Constant(value) => Some(*value),
            Answer::Type(_)
            | Answer::AdtTypeParameterNames(_)
            | Answer::StringReference(_)
            | Answer::BorrowedComparison(_)
            | Answer::ForgottenValue(_)
            | Answer::RecordFields(_)
            | Answer::MissingTraitMethods(_)
            | Answer::FullDrain(_)
            | Answer::Definition(_)
            | Answer::ManualPopIf(_)
            | Answer::Expansion(_)
            | Answer::UnsignedOperands(_)
            | Answer::Indexing(_)
            | Answer::MacroStability(_)
            | Answer::StableSince(_)
            | Answer::UndefinedLayout(_)
            | Answer::AnyBorrow(_)
            | Answer::Listed(_)
            | Answer::SharedIf(_)
            | Answer::Holds(_)
            | Answer::IndexRefutableSlice(_)
            | Answer::FloatComparison(_)
            | Answer::FloatConstValue(_)
            | Answer::ReceiverAdjustment(_)
            | Answer::Wildcard(_)
            | Answer::CloneEffect(_)
            | Answer::ClonedCopyItem(_)
            | Answer::DerefMethod(_)
            | Answer::UnwrapInResult(_)
            | Answer::TryErr(_)
            | Answer::Offsets(_)
            | Answer::Spans(_)
            | Answer::DebugAssertionMutations(_)
            | Answer::IteratorArgument
            | Answer::DisplayReceiver(_)
            | Answer::EnumCast(_)
            | Answer::VolatileRecord(_)
            | Answer::DefaultMethod(_)
            | Answer::SliceBytes(_)
            | Answer::ProjectedBorrow(_)
            | Answer::WrappedPointer(_)
            | Answer::FloatClamp(_)
            | Answer::FloatPower(_)
            | Answer::Sizes(_)
            | Answer::MapOr(_)
            | Answer::AsciiComparison(_)
            | Answer::AsciiReceiver(_)
            | Answer::BoundedRangeIndex { .. }
            | Answer::SliceDeref(_)
            | Answer::MutexAtomicType(_)
            | Answer::TraitMethodConflicts(_)
            | Answer::UnsafeOperations(_)
            | Answer::Unavailable(_) => None,
        }
    }
}

#[cfg(test)]
#[path = "tests/wire.rs"]
mod tests;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SliceBytes {
    pub receiver: String,
    pub references: u32,
    pub library: SliceLibrary,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum SliceLibrary {
    Std,
    Core,
}

/// Resolved receiver of a full-range borrow, with its original reference depth.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SliceDeref {
    Container { depth: u8 },
    Reborrow { depth: u8 },
    Shared { depth: u8 },
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DerefAdjustment {
    pub references: u32,
    pub changes: u32,
    pub mutable: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReturnContainer {
    Option,
    Result,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ErrorShape {
    Result,
    Poll,
    PollOption,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ErrorReturn {
    pub shape: ErrorShape,
    pub convert: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DrainSequence {
    Vec,
    VecDeque,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvidedMethod {
    pub name: String,
    pub since: Option<(u32, u32)>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DropKind {
    Direct,
    Fields,
}
