use crate::{
    ask,
    cast_input::{self, Scopes, Target},
    code_range,
    evaluation::Evaluation,
    written_msrv,
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, PointerCheck, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_lossless",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Cast {
    pub range: TextRange,
    same_type_range: TextRange,
    expression: TextRange,
    operand: TextRange,
    context: Evaluation,
    msrv: Option<written_msrv::Msrv>,
    has_macro_tokens: bool,
    operand_kind: CastOperand,
    target: Target,
    written_target: WrittenTarget,
    direct_decimal_integer_literal: bool,
    abs_method: bool,
    same_type_source: bool,
}

#[derive(Clone, Copy)]
enum WrittenTarget {
    Primitive(&'static str),
    RawPointer,
    Other,
}

impl WrittenTarget {
    fn primitive(self) -> Option<&'static str> {
        match self {
            Self::Primitive(name) => Some(name),
            Self::RawPointer | Self::Other => None,
        }
    }
}

#[derive(Clone, Copy)]
enum CastOperand {
    Path,
    PossibleEnum,
    Method,
    Other,
}

/// A direct parameter names an enum value at most. A block-local import
/// can shadow it, so leave those paths to the resolver.
fn parameter(path: &ast::PathExpr) -> bool {
    let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
        return false;
    };
    let name = name.text();
    if name == "self" {
        return true;
    }
    let Some(function) = path.syntax().ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    let Some(params) = function.param_list() else {
        return false;
    };
    if !params.params().any(|param| {
        let Some(ast::Pat::IdentPat(binding)) = param.pat() else {
            return false;
        };
        binding.name().is_some_and(|ident| ident.text() == name)
    }) {
        return false;
    }
    !path
        .syntax()
        .ancestors()
        .take_while(|node| node != function.syntax())
        .filter_map(ast::StmtList::cast)
        .any(|scope| {
            scope
                .statements()
                .any(|stmt| matches!(stmt, ast::Stmt::Item(ast::Item::Use(_))))
        })
}

impl Cast {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        Self::lower_in(node, &mut Scopes::default())
    }

    #[must_use]
    pub fn lower_in(node: &SyntaxNode, scopes: &mut Scopes) -> Option<Self> {
        let cast = ast::CastExpr::cast(node.clone())?;
        let operand = cast.expr()?;
        let mut ungrouped = operand.clone();
        while let ast::Expr::ParenExpr(paren) = ungrouped {
            ungrouped = paren.expr()?;
        }
        let operand_kind = if let ast::Expr::PathExpr(path) = &ungrouped {
            if parameter(path) {
                CastOperand::PossibleEnum
            } else {
                CastOperand::Path
            }
        } else if matches!(ungrouped, ast::Expr::MethodCallExpr(_)) {
            CastOperand::Method
        } else if matches!(ungrouped, ast::Expr::Literal(_) | ast::Expr::CastExpr(_)) {
            CastOperand::Other
        } else {
            CastOperand::PossibleEnum
        };
        let written_target = match cast.ty() {
            Some(ast::Type::PtrType(_)) => WrittenTarget::RawPointer,
            Some(ty) => {
                cast_input::primitive(ty).map_or(WrittenTarget::Other, WrittenTarget::Primitive)
            },
            None => WrittenTarget::Other,
        };
        let target = scopes.target(&cast, &ungrouped, written_target.primitive());
        let direct_decimal_integer_literal = direct_decimal_integer_literal(&operand);
        let abs_method = matches!(&operand, ast::Expr::MethodCallExpr(method)
            if method.name_ref().is_some_and(|name| name.text() == "abs")
                && method.arg_list().is_some_and(|args| args.args().next().is_none()));
        let same_type_source = direct_same_type_source(&operand);
        let mut same_type_range = node.text_range();
        let mut parent = cast.syntax().parent();
        while let Some(paren) = parent.and_then(ast::ParenExpr::cast) {
            same_type_range = code_range(paren.syntax());
            parent = paren.syntax().parent();
        }
        let context = Evaluation::of(node);
        Some(Self {
            range: code_range(node),
            same_type_range,
            expression: node.text_range(),
            operand: operand.syntax().text_range(),
            operand_kind,
            target,
            context,
            msrv: written_msrv::inherited(node),
            has_macro_tokens: node
                .descendants()
                .any(|descendant| ast::MacroCall::can_cast(descendant.kind())),
            written_target,
            direct_decimal_integer_literal,
            abs_method,
            same_type_source,
        })
    }

    #[must_use]
    pub fn is_runtime(&self) -> bool {
        matches!(self.context, Evaluation::Runtime)
    }

    #[must_use]
    pub fn has_macro_tokens(&self) -> bool {
        self.has_macro_tokens
    }

    #[must_use]
    pub fn target_primitive(&self) -> Option<&'static str> {
        self.written_target.primitive()
    }

    #[must_use]
    pub fn may_be_slice(&self) -> bool {
        matches!(self.target, Target::Uncertain)
    }

    #[must_use]
    pub fn may_be_same_primitive(&self) -> bool {
        self.target_primitive().is_some() && !matches!(self.target, Target::DifferentParameter)
    }

    #[must_use]
    pub fn is_abs_method(&self) -> bool {
        self.abs_method
    }

    #[must_use]
    pub fn binding_question(&self) -> Option<Ask> {
        matches!(self.target, Target::NamedReturn)
            .then(|| ask(self.operand, Want::UnadjustedExpression))
    }

    #[must_use]
    pub fn raw_pointer_question(&self) -> Option<Ask> {
        (matches!(self.written_target, WrittenTarget::RawPointer) && !self.has_macro_tokens).then(
            || {
                ask(
                    self.expression,
                    Want::PointerCheck(PointerCheck::RedundantCast),
                )
            },
        )
    }

    #[must_use]
    pub fn unnecessary_cast_source_question(&self) -> Option<Ask> {
        if self.is_method_float_cast() {
            return Some(ask(self.expression, Want::UnnecessaryCastSource));
        }
        (self.target_primitive().is_some() && self.has_path_operand() && !self.same_type_source)
            .then(|| ask(self.operand, Want::UnnecessaryCastSource))
    }

    pub(crate) fn is_method_float_cast(&self) -> bool {
        matches!(self.operand_kind, CastOperand::Method)
            && matches!(self.target_primitive(), Some("f32" | "f64"))
    }

    #[must_use]
    pub fn integer_to_float_literal_question(&self) -> Option<Ask> {
        (self.direct_decimal_integer_literal
            && !self.has_macro_tokens
            && matches!(self.target_primitive(), Some("f32" | "f64")))
        .then(|| ask(self.operand, Want::DirectConstant))
    }

    #[must_use]
    pub fn is_same_type_source_safe(&self, facts: &Facts) -> bool {
        self.same_type_source
            || self.binding_question().is_some_and(|question| {
                facts.answer(question.span, question.want)
                    == Some(&whippy_evidence::Answer::Holds(true))
            })
            || self
                .unnecessary_cast_source_question()
                .is_some_and(|question| {
                    facts.answer(question.span, question.want)
                        == Some(&whippy_evidence::Answer::Holds(true))
                })
    }

    #[must_use]
    pub fn same_type_range(&self) -> TextRange {
        self.same_type_range
    }

    pub(crate) fn has_path_operand(&self) -> bool {
        matches!(self.operand_kind, CastOperand::Path)
    }

    pub(crate) fn may_have_enum_operand(&self) -> bool {
        !matches!(self.operand_kind, CastOperand::Other)
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 2] {
        [
            ask(self.operand, Want::Type),
            ask(self.expression, Want::Type),
        ]
    }

    pub(crate) fn in_assertion(
        mut self,
        call: &SyntaxNode,
        source: &dyn Fn(TextRange) -> Option<TextRange>,
    ) -> Option<Self> {
        self.range = source(self.range)?;
        self.expression = source(self.expression)?;
        self.operand = source(self.operand)?;
        self.same_type_range = source(self.same_type_range)?;
        self.context = Evaluation::of(call);
        self.msrv = written_msrv::inherited(call);
        Some(self)
    }

    pub(crate) fn operand_range(&self) -> TextRange {
        self.operand
    }

    pub(crate) fn supports(
        &self,
        version: (u32, u32),
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> bool {
        match self.msrv {
            None => false,
            Some(written_msrv::Msrv::Explicit(major, minor)) => (major, minor) >= version,
            Some(written_msrv::Msrv::Unspecified) => match configured {
                Some(text) => written_msrv::parse(text).is_some_and(|v| v >= version),
                None => manifest.is_none_or(|v| v >= (version.0.into(), version.1.into())),
            },
        }
    }

    #[must_use]
    pub fn boolean_question(
        &self,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Ask> {
        let supports_boolean = self.supports((1, 28), configured, manifest);
        (self.is_runtime() && supports_boolean).then(|| ask(self.operand, Want::Boolean))
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        if !self.is_runtime() {
            return None;
        }
        let [operand, expression] = self.asks();
        let target = facts.type_of(expression.span)?;
        let source = facts.type_of(operand.span);
        if let Some(candidate) = source.and_then(|source| widening(self.range, source, target)) {
            return Some(candidate);
        }
        let boolean = integer_width(target).is_some()
            && self
                .boolean_question(configured, manifest)
                .is_some_and(|question| facts.holds(question.span, question.want));
        let float = match (source, target) {
            (Some(Type::Float(source)), Type::Float(target)) => source == "f32" && target == "f64",
            (Some(source), Type::Float(target)) => {
                fixed_integer(source).is_some_and(|(_, width)| {
                    (target == "f32" && width < 32) || (target == "f64" && width < 64)
                })
            },
            _ => false,
        };
        (boolean || float).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "lossless cast can be expressed using From",
        })
    }
}

fn direct_same_type_source(expression: &ast::Expr) -> bool {
    let mut source = expression.clone();
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Unsupported written cast sources cannot prove an equivalent conversion"
        )]
        match source {
            ast::Expr::ParenExpr(paren) => {
                let Some(inner) = paren.expr() else {
                    return false;
                };
                source = inner;
            },
            ast::Expr::Literal(_) | ast::Expr::CastExpr(_) => return true,
            ast::Expr::PrefixExpr(prefix) => {
                let Some(inner) = prefix.expr() else {
                    return false;
                };
                if matches!(inner, ast::Expr::Literal(_) | ast::Expr::CastExpr(_)) {
                    source = inner;
                } else {
                    return false;
                }
            },
            ast::Expr::CallExpr(call) => {
                let Some(ast::Expr::PathExpr(function)) = call.expr() else {
                    return false;
                };
                return function
                    .path()
                    .is_some_and(|path| path.qualifier().is_none());
            },
            _ => return false,
        }
    }
}

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expression {
        expression = paren.expr()?;
    }
    Some(expression)
}

fn decimal_integer_literal(literal: &ast::Literal) -> bool {
    matches!(literal.kind(), ast::LiteralKind::IntNumber(number)
        if number.radix() == ast::Radix::Decimal)
}

fn direct_decimal_integer_literal(expression: &ast::Expr) -> bool {
    let Some(expression) = ungroup(expression.clone()) else {
        return false;
    };
    if let ast::Expr::Literal(literal) = expression {
        return decimal_integer_literal(&literal);
    }
    let ast::Expr::PrefixExpr(prefix) = expression else {
        return false;
    };
    prefix.op_kind() == Some(ast::UnaryOp::Neg)
        && prefix.expr().is_some_and(|inner| {
            matches!(inner, ast::Expr::Literal(literal)
                if decimal_integer_literal(&literal))
        })
}

#[must_use]
pub fn expanded(range: TextRange, cast: &whippy_evidence::TemplateCast) -> Option<Candidate> {
    widening(range, &cast.source, &cast.target)
}

fn widening(range: TextRange, source: &Type, target: &Type) -> Option<Candidate> {
    let (from_sign, from_bits) = fixed_integer(source)?;
    let (to_sign, to_bits) = fixed_integer(target)?;
    (from_bits < to_bits && (from_sign == Signedness::Unsigned || to_sign == Signedness::Signed))
        .then_some(Candidate {
            lint: &LINT,
            range,
            message: "lossless cast between integer types",
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signedness {
    Signed,
    Unsigned,
}

pub(crate) fn fixed_integer(ty: &Type) -> Option<(Signedness, u8)> {
    let Type::Integer(name) = ty else {
        return None;
    };
    use Signedness::{Signed, Unsigned};
    Some(match name.as_str() {
        "i8" => (Signed, 8),
        "i16" => (Signed, 16),
        "i32" => (Signed, 32),
        "i64" => (Signed, 64),
        "i128" => (Signed, 128),
        "u8" => (Unsigned, 8),
        "u16" => (Unsigned, 16),
        "u32" => (Unsigned, 32),
        "u64" => (Unsigned, 64),
        "u128" => (Unsigned, 128),
        _ => return None,
    })
}

#[derive(PartialEq, Eq)]
pub(crate) enum IntegerWidth {
    Pointer,
    Fixed(u8),
}

pub(crate) fn integer_width(ty: &Type) -> Option<(Signedness, IntegerWidth)> {
    if let Type::Integer(name) = ty {
        match name.as_str() {
            "isize" => return Some((Signedness::Signed, IntegerWidth::Pointer)),
            "usize" => return Some((Signedness::Unsigned, IntegerWidth::Pointer)),
            _ => {},
        }
    }
    fixed_integer(ty).map(|(sign, width)| (sign, IntegerWidth::Fixed(width)))
}
