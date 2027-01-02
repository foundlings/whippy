use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{
    Answer, Ask, Definition, Facts, Origin, Owner, StandardItem, StandardVariant, Type, Want,
};
use whippy_levels::Lint;

use crate::{ask, code_range, extraction::ungroup};

#[derive(Clone, Copy)]
pub(crate) enum Container {
    Option,
    Result,
    OptionOrResult,
}

impl Container {
    fn includes(self, path: &str) -> bool {
        matches!(
            (self, path),
            (Self::Option | Self::OptionOrResult, "option::Option")
                | (Self::Result | Self::OptionOrResult, "result::Result")
        )
    }
}

pub(crate) enum Proof {
    Holds(Ask),
    Method(Ask, Container),
    NamedMethod(Ask, Container, &'static str),
    Unadjusted(Ask, Container),
    Standard(Ask, StandardItem),
    Variant(Ask, StandardVariant),
    BorrowedOption(Ask),
    OptionType(Ask),
    SameOptionTypes(Ask),
    StringValue(Ask),
    StringSlice(Ask),
    UselessAsRef(Ask),
    OptionAsRefClone(Ask),
    OwnedComparison(Ask),
    NoDrop(Ask),
    NumericValue(Ask),
    FloatValue(Ask),
    ByteVector(Ask),
}

impl Proof {
    pub(crate) fn item(node: &impl AstNode, item: StandardItem) -> Self {
        Self::Holds(ask(node.syntax().text_range(), Want::StandardItem(item)))
    }

    pub(crate) fn boolean(node: &impl AstNode) -> Self {
        Self::Holds(ask(node.syntax().text_range(), Want::Boolean))
    }

    pub(crate) fn same_local(first: &impl AstNode, second: &impl AstNode) -> Self {
        let first_span = ask(first.syntax().text_range(), Want::Type).span;
        Self::Holds(ask(
            second.syntax().text_range(),
            Want::SameLocal(first_span),
        ))
    }

    pub(crate) fn unchanged(node: &impl AstNode) -> Self {
        Self::Holds(ask(node.syntax().text_range(), Want::UnadjustedExpression))
    }

    pub(crate) fn method(node: &impl AstNode, owner: Container) -> Self {
        Self::Method(ask(node.syntax().text_range(), Want::Definition), owner)
    }

    pub(crate) fn named_method(node: &impl AstNode, owner: Container, name: &'static str) -> Self {
        Self::NamedMethod(
            ask(node.syntax().text_range(), Want::Definition),
            owner,
            name,
        )
    }

    pub(crate) fn unadjusted(node: &impl AstNode, container: Container) -> Self {
        Self::Unadjusted(ask(node.syntax().text_range(), Want::Type), container)
    }

    pub(crate) fn variant(node: &impl AstNode, variant: StandardVariant) -> Self {
        Self::Variant(
            ask(node.syntax().text_range(), Want::StandardVariant(variant)),
            variant,
        )
    }

    pub(crate) fn standard(node: &impl AstNode, item: StandardItem) -> Self {
        Self::Standard(
            ask(node.syntax().text_range(), Want::StandardItem(item)),
            item,
        )
    }

    pub(crate) fn borrowed_option(node: &impl AstNode) -> Self {
        Self::BorrowedOption(ask(node.syntax().text_range(), Want::Type))
    }

    pub(crate) fn option_type(node: &impl AstNode) -> Self {
        Self::OptionType(ask(node.syntax().text_range(), Want::Type))
    }

    pub(crate) fn same_option_types(left: &impl AstNode, right: &impl AstNode) -> Self {
        Self::SameOptionTypes(ask(
            right.syntax().text_range(),
            Want::SameType(crate::ask(left.syntax().text_range(), Want::Type).span),
        ))
    }

    pub(crate) fn string_value(node: &impl AstNode) -> Self {
        Self::StringValue(ask(node.syntax().text_range(), Want::Type))
    }

    pub(crate) fn string_slice(node: &impl AstNode) -> Self {
        Self::StringSlice(ask(node.syntax().text_range(), Want::StringSlice))
    }

    pub(crate) fn useless_as_ref(node: &impl AstNode) -> Self {
        Self::UselessAsRef(ask(node.syntax().text_range(), Want::UselessAsRef))
    }

    pub(crate) fn option_as_ref_clone(node: &impl AstNode) -> Self {
        Self::OptionAsRefClone(ask(node.syntax().text_range(), Want::OptionAsRefClone))
    }

    pub(crate) fn owned_comparison(call: &impl AstNode, other: &impl AstNode) -> Self {
        let other_span = ask(other.syntax().text_range(), Want::Type).span;
        Self::OwnedComparison(ask(
            call.syntax().text_range(),
            Want::OwnedComparison(other_span),
        ))
    }

    pub(crate) fn no_drop(node: &impl AstNode) -> Self {
        Self::NoDrop(ask(node.syntax().text_range(), Want::NeedsDrop))
    }

    pub(crate) fn numeric_value(node: &impl AstNode) -> Self {
        Self::NumericValue(ask(node.syntax().text_range(), Want::Type))
    }

    fn ask(&self) -> Ask {
        match self {
            Self::Holds(ask)
            | Self::Method(ask, _)
            | Self::NamedMethod(ask, _, _)
            | Self::Unadjusted(ask, _)
            | Self::Standard(ask, _)
            | Self::Variant(ask, _)
            | Self::BorrowedOption(ask)
            | Self::OptionType(ask)
            | Self::SameOptionTypes(ask)
            | Self::StringValue(ask)
            | Self::StringSlice(ask)
            | Self::UselessAsRef(ask)
            | Self::OptionAsRefClone(ask)
            | Self::OwnedComparison(ask)
            | Self::NoDrop(ask)
            | Self::NumericValue(ask)
            | Self::ByteVector(ask)
            | Self::FloatValue(ask) => *ask,
        }
    }

    fn holds(&self, facts: &Facts) -> bool {
        match *self {
            Self::Method(ask, container) => matches!(
                facts.definition(ask.span),
                Some(Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, .. })
                    if container.includes(path)
            ),
            Self::NamedMethod(ask, container, name) => matches!(
                facts.definition(ask.span),
                Some(Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name: found })
                    if container.includes(path) && found == name
            ),
            Self::Unadjusted(ask, container) => matches!(
                facts.type_of(ask.span),
                Some(Type::Adt { origin: Origin::Builtin, path, .. }) if container.includes(path)
            ),
            Self::Standard(ask, item) => facts.holds(ask.span, Want::StandardItem(item)),
            Self::Variant(ask, variant) => facts.holds(ask.span, Want::StandardVariant(variant)),
            Self::BorrowedOption(ask) => {
                let Some(mut ty) = facts.type_of(ask.span) else {
                    return false;
                };
                while let Type::Reference(inner) = ty {
                    ty = inner;
                }
                matches!(ty, Type::Adt { origin: Origin::Builtin, path, .. } if path == "option::Option")
            },
            Self::OptionType(ask) => matches!(
                facts.type_of(ask.span),
                Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "option::Option"
            ),
            Self::Holds(ask)
            | Self::SameOptionTypes(ask)
            | Self::StringSlice(ask)
            | Self::OwnedComparison(ask)
            | Self::UselessAsRef(ask)
            | Self::OptionAsRefClone(ask) => facts.holds(ask.span, ask.want),
            Self::ByteVector(ask) => matches!(facts.type_of(ask.span),
                Some(Type::Adt { origin: Origin::Builtin, path, arguments }) if path == "vec::Vec"
                && matches!(arguments.first(), Some(Type::Integer(name)) if name == "u8")),
            Self::FloatValue(ask) => matches!(facts.type_of(ask.span), Some(Type::Float(_))),
            Self::NumericValue(ask) => matches!(
                facts.type_of(ask.span),
                Some(Type::Integer(_) | Type::Float(_))
            ),
            Self::NoDrop(ask) => {
                matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(false)))
            },
            Self::StringValue(ask) => matches!(
                facts.type_of(ask.span),
                Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "string::String"
            ),
        }
    }
}

struct Minimum {
    version: (u32, u32),
    written: crate::written_msrv::Msrv,
}

pub struct Site {
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    message: &'static str,
    required: Vec<Proof>,
    alternatives: Vec<Proof>,
    minimum: Option<Minimum>,
}

impl Site {
    pub(crate) fn new(
        node: &SyntaxNode,
        lint: &'static Lint<'static>,
        message: &'static str,
        required: impl IntoIterator<Item = Proof>,
    ) -> Self {
        Self {
            range: code_range(node),
            lint,
            message,
            required: required.into_iter().collect(),
            alternatives: Vec::new(),
            minimum: None,
        }
    }

    pub(crate) fn with_minimum(mut self, node: &SyntaxNode, version: (u32, u32)) -> Option<Self> {
        self.minimum = Some(Minimum {
            version,
            written: crate::written_msrv::inherited(node)?,
        });
        Some(self)
    }

    #[must_use]
    pub fn available(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        use crate::written_msrv::{Msrv, parse};
        self.minimum.as_ref().is_none_or(|minimum| {
            let required = (u64::from(minimum.version.0), u64::from(minimum.version.1));
            let effective = match minimum.written {
                Msrv::Explicit(major, minor) => Some((u64::from(major), u64::from(minor))),
                Msrv::Unspecified => match configured {
                    Some(configured) => {
                        return parse(configured).is_some_and(|version| version >= minimum.version);
                    },
                    None => manifest,
                },
            };
            effective.is_none_or(|version| version >= required)
        })
    }

    pub(crate) fn starting_at(mut self, start: &ast::NameRef) -> Self {
        self.range = TextRange::new(start.syntax().text_range().start(), self.range.end());
        self
    }

    pub(crate) fn with_alternatives(mut self, alternatives: Vec<Proof>) -> Self {
        self.alternatives = alternatives;
        self
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.required
            .iter()
            .chain(&self.alternatives)
            .map(Proof::ask)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (self.required.iter().all(|proof| proof.holds(facts))
            && (self.alternatives.is_empty()
                || self.alternatives.iter().any(|proof| proof.holds(facts))))
        .then_some(Candidate {
            lint: self.lint,
            range: self.range,
            message: self.message,
        })
    }
}

#[cfg(test)]
pub(crate) fn test_facts(site: &Site, standard: bool, ty: Type) -> Facts {
    use whippy_evidence::{Answer, Fact, Provenance};

    let ty = std::sync::Arc::new(ty);
    site.questions()
        .map(|ask| Fact {
            ask,
            answer: match ask.want {
                Want::TupleArrayConversion
                | Want::ActiveCellInitializer
                | Want::UnsafeOperations => {
                    Answer::Unavailable(whippy_evidence::Reason::UnknownType)
                },
                Want::StandardItem(_)
                | Want::SliceBytes
                | Want::ProjectedBorrow(_)
                | Want::OrderedProjection(_)
                | Want::OwnedComparison(_)
                | Want::SameWrittenType(_)
                | Want::SameType(_)
                | Want::GlobMember(_)
                | Want::UnadjustedOrSamePayload(_)
                | Want::SameReferent(_)
                | Want::SameLocal(_)
                | Want::StandardSubMethod
                | Want::UselessAsRef
                | Want::OptionAsRefClone
                | Want::StringSlice => Answer::Holds(standard),
                Want::Type => Answer::Type((*ty).clone()),
                Want::Receiver => Answer::Type(Type::Reference(Box::new(Type::Other))),
                Want::FutureCheck(_)
                | Want::RequiresInitialization(_)
                | Want::MacroOperand(_)
                | Want::FormatCapture(_)
                | Want::FormattingBorrow(_)
                | Want::ExplicitWrite
                | Want::TraitImplementation(_)
                | Want::LocalFloatInfinities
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
                | Want::EagerDeref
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
                | Want::TraitBoundDuplicates
                | Want::RepeatedTraitBound(_)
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
                | Want::ForgetsCopy
                | Want::ForgetsReference
                | Want::NeedsDrop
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
                | Want::BooleanConstant(_)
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
                | Want::RedundantPubCrate => Answer::Holds(false),
            },
            provenance: Provenance::Source,
        })
        .collect()
}

pub(crate) fn one(call: &impl HasArgList) -> Option<ast::Expr> {
    let args = call.arg_list()?;
    let mut args = args.args();
    let only = ungroup(args.next()?)?;
    args.next().is_none().then_some(only)
}

pub(crate) fn pair(call: &impl HasArgList) -> Option<(ast::Expr, ast::Expr)> {
    let args = call.arg_list()?;
    let mut args = args.args();
    let first = ungroup(args.next()?)?;
    let second = ungroup(args.next()?)?;
    args.next().is_none().then_some((first, second))
}

pub(crate) fn path(expr: ast::Expr) -> Option<ast::PathExpr> {
    let ast::Expr::PathExpr(path) = ungroup(expr)? else {
        return None;
    };
    Some(path)
}

pub(crate) fn constructor(expr: ast::Expr) -> Option<ast::PathExpr> {
    let ast::Expr::CallExpr(call) = ungroup(expr)? else {
        return None;
    };
    one(&call)?;
    path(call.expr()?)
}

pub(crate) fn closure(expr: ast::Expr) -> Option<(ast::Pat, ast::Expr)> {
    let ast::Expr::ClosureExpr(closure) = ungroup(expr)? else {
        return None;
    };
    let params = closure.param_list()?;
    let mut params = params.params();
    let parameter = params.next()?.pat()?;
    if params.next().is_some() {
        return None;
    }
    Some((parameter, closure.body()?))
}

pub(crate) fn empty_blocks(mut body: ast::Expr) -> Option<ast::Expr> {
    loop {
        body = ungroup(body)?;
        let ast::Expr::BlockExpr(block) = body else {
            return Some(body);
        };
        if block.modifier().is_some() || block.label().is_some() {
            return None;
        }
        let statements = block.stmt_list()?;
        if statements.statements().next().is_some() {
            return None;
        }
        body = statements.tail_expr()?;
    }
}

pub(crate) fn forwards(parameter: ast::Pat, expression: ast::Expr) -> Option<()> {
    use ast::HasName;
    let ast::Pat::IdentPat(parameter) = parameter else {
        return None;
    };
    if parameter.ref_token().is_some() || parameter.pat().is_some() {
        return None;
    }
    let written = path(expression)?.path()?;
    (written.as_single_name_ref()?.text() == parameter.name()?.text()).then_some(())
}

enum ForwardedValue {
    Local(String),
    Tuple(Vec<String>),
}

fn ungroup_forwarded(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(parenthesized) = expression {
        expression = parenthesized.expr()?;
    }
    Some(expression)
}

fn local_binding_name(pattern: ast::Pat) -> Option<String> {
    let ast::Pat::IdentPat(binding) = pattern else {
        return None;
    };
    if binding.ref_token().is_some() || binding.mut_token().is_some() || binding.pat().is_some() {
        return None;
    }
    Some(binding.name()?.text().to_owned())
}

fn tuple_binding_names(pattern: ast::Pat) -> Option<Vec<String>> {
    let ast::Pat::TuplePat(tuple) = pattern else {
        return None;
    };
    let names = tuple
        .fields()
        .map(local_binding_name)
        .collect::<Option<Vec<_>>>()?;
    (names.len() >= 2).then_some(names)
}

fn local_path_name(expression: ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = ungroup_forwarded(expression)? else {
        return None;
    };
    Some(path.path()?.as_single_name_ref()?.text().to_owned())
}

fn tuple_output_names(expression: ast::Expr) -> Option<Vec<String>> {
    let ast::Expr::TupleExpr(tuple) = ungroup_forwarded(expression)? else {
        return None;
    };
    let names = tuple
        .fields()
        .map(local_path_name)
        .collect::<Option<Vec<_>>>()?;
    (names.len() >= 2).then_some(names)
}

pub(crate) fn forwarded_identity_output(parameter: ast::Pat, body: ast::Expr) -> Option<ast::Expr> {
    let initial = if let Some(name) = local_binding_name(parameter.clone()) {
        ForwardedValue::Local(name)
    } else {
        ForwardedValue::Tuple(tuple_binding_names(parameter)?)
    };
    let (statements, output) = forwarding_parts(body)?;
    let mut current = initial;
    for statement in statements {
        let ast::Stmt::LetStmt(binding) = statement else {
            return None;
        };
        if binding.ty().is_some()
            || binding.let_else().is_some()
            || binding.attrs().next().is_some()
        {
            return None;
        }
        let source = local_path_name(binding.initializer()?)?;
        let ForwardedValue::Local(previous) = current else {
            return None;
        };
        if source != previous {
            return None;
        }
        current = if let Some(name) = local_binding_name(binding.pat()?) {
            ForwardedValue::Local(name)
        } else {
            ForwardedValue::Tuple(tuple_binding_names(binding.pat()?)?)
        };
    }
    match current {
        ForwardedValue::Local(name) => {
            (local_path_name(output.clone()).as_deref() == Some(name.as_str())).then_some(output)
        },
        ForwardedValue::Tuple(names) => {
            (tuple_output_names(output.clone()).as_ref() == Some(&names)).then_some(output)
        },
    }
}

fn forwarding_parts(body: ast::Expr) -> Option<(Vec<ast::Stmt>, ast::Expr)> {
    match ungroup_forwarded(body)? {
        ast::Expr::BlockExpr(block) if block.modifier().is_none() && block.label().is_none() => {
            let statements = block.stmt_list()?;
            let mut preceding = statements.statements().collect::<Vec<_>>();
            if let Some(tail) = statements.tail_expr() {
                return Some((preceding, tail));
            }
            let ast::Stmt::ExprStmt(statement) = preceding.pop()? else {
                return None;
            };
            let ast::Expr::ReturnExpr(returned) = statement.expr()? else {
                return None;
            };
            Some((preceding, returned.expr()?))
        },
        ast::Expr::ReturnExpr(returned) => Some((Vec::new(), returned.expr()?)),
        expression => Some((Vec::new(), expression)),
    }
}

#[cfg(test)]
pub(crate) fn control(
    lower: impl Fn(&SyntaxNode) -> Vec<Site>,
    positive: &str,
    negative: &str,
    primary: &str,
    question: Want,
) {
    use ra_ap_syntax::{Edition, SourceFile};

    let sites = |written: &str| {
        SourceFile::parse(written, Edition::Edition2024)
            .tree()
            .syntax()
            .descendants()
            .flat_map(|node| lower(&node))
            .collect::<Vec<_>>()
    };
    let retained = sites(positive);
    assert!(!retained.is_empty());
    assert!(retained.iter().all(|site| {
        Some(usize::from(site.range.start())) == positive.find(primary)
            && site.check(&Facts::default()).is_none()
    }));
    assert!(
        retained
            .iter()
            .flat_map(Site::questions)
            .any(|ask| ask.want == question)
    );
    assert!(sites(negative).is_empty());
}
