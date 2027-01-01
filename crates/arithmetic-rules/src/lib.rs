//! `clippy::arithmetic_side_effects` for direct runtime operators.
pub mod float_arithmetic;
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, HasArgList, HasAttrs, UnaryOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{
    Answer, Ask, Constant, Definition, Facts, Origin, Owner, Span, TemplateArithmetic,
    TemplateArithmeticOp, Type, UnsignedOperand, UnsignedOperands, Want,
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::arithmetic_side_effects",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
enum Shape {
    Binary {
        op: ArithOp,
        lhs: Span,
        rhs: Span,
        unsigned_call: bool,
    },
    Negation {
        operand: Span,
        dereferenced: Option<Span>,
    },
    DivisionMethod {
        receiver: Span,
    },
    OperatorMethod {
        receiver: Span,
        argument: Span,
        borrowed: bool,
    },
    MacroExpansion,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Placement {
    Root,
    Nested,
}

/// One operation the lint can apply to, before any type is known.
#[derive(Clone, Copy)]
pub struct Operation {
    pub range: TextRange,
    expression: Span,
    placement: Placement,
    shape: Shape,
}

fn span(node: &SyntaxNode) -> Span {
    let range = node.text_range();
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

fn operator(expr: &ast::BinExpr) -> Option<ArithOp> {
    match expr.op_kind()? {
        BinaryOp::ArithOp(op) => Some(op),
        BinaryOp::Assignment { op } => op,
        BinaryOp::LogicOp(_) | BinaryOp::CmpOp(_) => None,
    }
}

/// Clippy reports nothing inside a test function, closures and nested items included.
fn in_test_function(node: &SyntaxNode) -> bool {
    node.ancestors()
        .filter_map(ast::Fn::cast)
        .flat_map(|function| function.attrs())
        .filter_map(|attribute| attribute.meta())
        .any(|meta| {
            let text = meta.syntax().text().to_string();
            let path = text.split_once('(').map_or(text.as_str(), |(path, _)| path);
            let name = path.rsplit_once("::").map_or(path, |(_, name)| name);
            matches!(name.trim(), "test" | "bench")
        })
}

/// Constant contexts belong to the compiler. A nested operation can only
/// report with evidence for a supported operation.
fn placement(node: &SyntaxNode) -> Option<Placement> {
    let mut placement = Placement::Root;
    for parent in node.ancestors().skip(1) {
        if matches!(
            parent.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || (matches!(parent.kind(), SyntaxKind::FN | SyntaxKind::BLOCK_EXPR)
            && parent
                .children_with_tokens()
                .any(|token| token.kind() == SyntaxKind::CONST_KW))
        {
            return None;
        }
        if ast::BinExpr::cast(parent).is_some_and(|outer| operator(&outer).is_some()) {
            placement = Placement::Nested;
        }
    }
    Some(placement)
}

fn dereferenced(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    let ast::Expr::PrefixExpr(prefix) = expr else {
        return None;
    };
    (prefix.op_kind() == Some(UnaryOp::Deref))
        .then(|| prefix.expr())
        .flatten()
}

fn written_reference(mut expr: ast::Expr) -> bool {
    while let ast::Expr::ParenExpr(paren) = expr {
        let Some(inner) = paren.expr() else {
            return false;
        };
        expr = inner;
    }
    matches!(expr, ast::Expr::RefExpr(_))
}

fn direct_call(mut expr: ast::Expr) -> bool {
    loop {
        let inner = if let ast::Expr::ParenExpr(paren) = expr {
            paren.expr()
        } else if let ast::Expr::RefExpr(reference) = expr {
            reference.expr()
        } else {
            return matches!(expr, ast::Expr::CallExpr(_));
        };
        let Some(inner) = inner else {
            return false;
        };
        expr = inner;
    }
}

impl Operation {
    #[must_use]
    pub fn is_macro_expansion(&self) -> bool {
        matches!(self.shape, Shape::MacroExpansion)
    }

    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(expression) = ast::MacroExpr::cast(node.clone()) {
            let call = expression.macro_call()?;
            if in_test_function(node) {
                return None;
            }
            let range = call.syntax().text_range();
            return Some(Self {
                range,
                expression: span(call.syntax()),
                placement: Placement::Root,
                shape: Shape::MacroExpansion,
            });
        }
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let name = call.name_ref()?;
            let division = matches!(
                name.text(),
                "saturating_div" | "wrapping_div" | "wrapping_rem" | "wrapping_rem_euclid"
            );
            if !(division || matches!(name.text(), "add" | "add_assign" | "sub_assign"))
                || placement(node)? != Placement::Root
                || in_test_function(node)
            {
                return None;
            }
            let mut args = call.arg_list()?.args();
            let argument = args.next()?;
            if args.next().is_some() {
                return None;
            }
            let receiver = call.receiver()?;
            let expression = span(node);
            return if division {
                Some(Self {
                    range: argument.syntax().text_range(),
                    expression,
                    placement: Placement::Root,
                    shape: Shape::DivisionMethod {
                        receiver: span(receiver.syntax()),
                    },
                })
            } else {
                Some(Self {
                    range: node.text_range(),
                    expression,
                    placement: Placement::Root,
                    shape: Shape::OperatorMethod {
                        receiver: span(receiver.syntax()),
                        argument: span(argument.syntax()),
                        borrowed: written_reference(receiver) || written_reference(argument),
                    },
                })
            };
        }
        let shape = if let Some(bin) = ast::BinExpr::cast(node.clone()) {
            let op = operator(&bin)?;
            if matches!(
                op,
                ArithOp::Shl | ArithOp::Shr | ArithOp::BitXor | ArithOp::BitOr | ArithOp::BitAnd
            ) {
                return None;
            }
            let lhs = bin.lhs()?;
            let rhs = bin.rhs()?;
            Shape::Binary {
                op,
                lhs: span(lhs.syntax()),
                rhs: span(rhs.syntax()),
                unsigned_call: matches!(op, ArithOp::Add | ArithOp::Mul)
                    && (direct_call(lhs) || direct_call(rhs)),
            }
        } else {
            let prefix = ast::PrefixExpr::cast(node.clone())?;
            if prefix.op_kind() != Some(UnaryOp::Neg) {
                return None;
            }
            let operand = prefix.expr()?;
            Shape::Negation {
                operand: span(operand.syntax()),
                dereferenced: dereferenced(operand).map(|expr| span(expr.syntax())),
            }
        };
        let placement = placement(node)?;
        if in_test_function(node)
            || (placement == Placement::Nested
                && matches!(
                    shape,
                    Shape::Negation {
                        dereferenced: None,
                        ..
                    }
                ))
        {
            return None;
        }
        let range = if placement == Placement::Nested {
            node.ancestors()
                .skip(1)
                .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
                .last()
                .map_or_else(|| node.text_range(), |parent| parent.text_range())
        } else {
            node.text_range()
        };
        Some(Self {
            range,
            expression: span(node),
            placement,
            shape,
        })
    }

    /// Primitive shifts are exempt. Only a resolved overload may report one.
    #[must_use]
    pub fn overloaded_shift(node: &SyntaxNode) -> Option<Self> {
        let bin = ast::BinExpr::cast(node.clone())?;
        let op = operator(&bin)?;
        if !matches!(op, ArithOp::Shl | ArithOp::Shr)
            || placement(node)? != Placement::Root
            || in_test_function(node)
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            expression: span(node),
            placement: Placement::Root,
            shape: Shape::Binary {
                op,
                lhs: span(bin.lhs()?.syntax()),
                rhs: span(bin.rhs()?.syntax()),
                unsigned_call: false,
            },
        })
    }

    fn diagnostic_span(&self) -> Span {
        Span {
            start: self.range.start().into(),
            end: self.range.end().into(),
        }
    }

    #[must_use]
    pub fn asks(&self, allowed_types: &[String]) -> Vec<Ask> {
        let (spans, unsigned_call) = match self.shape {
            Shape::Binary {
                lhs,
                rhs,
                unsigned_call,
                ..
            } => ([lhs, rhs], unsigned_call),
            Shape::Negation {
                operand,
                dereferenced,
            } => {
                return vec![
                    Ask {
                        span: operand,
                        want: Want::Type,
                    },
                    Ask {
                        span: operand,
                        want: Want::Constant,
                    },
                    Ask {
                        span: self.expression,
                        want: Want::Operator,
                    },
                ]
                .into_iter()
                .chain(dereferenced.map(|span| Ask {
                    span,
                    want: Want::Type,
                }))
                .collect();
            },
            Shape::OperatorMethod {
                receiver, argument, ..
            } => {
                let mut asks = vec![
                    Ask {
                        span: self.diagnostic_span(),
                        want: Want::Definition,
                    },
                    Ask {
                        span: receiver,
                        want: Want::Type,
                    },
                    Ask {
                        span: receiver,
                        want: Want::DirectConstant,
                    },
                    Ask {
                        span: receiver,
                        want: Want::Constant,
                    },
                    Ask {
                        span: argument,
                        want: Want::Constant,
                    },
                ];
                if !allowed_types.is_empty() {
                    asks.push(Ask {
                        span: argument,
                        want: Want::Type,
                    });
                }
                return asks;
            },
            Shape::DivisionMethod { receiver } => {
                return vec![
                    Ask {
                        span: self.expression,
                        want: Want::Definition,
                    },
                    Ask {
                        span: receiver,
                        want: Want::Receiver,
                    },
                    Ask {
                        span: self.diagnostic_span(),
                        want: Want::DirectConstant,
                    },
                ];
            },
            Shape::MacroExpansion => {
                return vec![Ask {
                    span: self.expression,
                    want: Want::Expansion,
                }];
            },
        };
        let resolves_overload = self.placement == Placement::Root
            || matches!(
                self.shape,
                Shape::Binary {
                    op: ArithOp::Div | ArithOp::Rem,
                    ..
                }
            );
        spans
            .into_iter()
            .flat_map(|span| [Want::Type, Want::Constant].map(|want| Ask { span, want }))
            .chain(resolves_overload.then_some(Ask {
                span: self.expression,
                want: Want::Operator,
            }))
            .chain(unsigned_call.then_some(Ask {
                span: self.expression,
                want: Want::UnsignedOperands,
            }))
            .collect()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.check_with_allowed_types(facts, &[])
    }

    fn check_with_allowed_types(
        &self,
        facts: &Facts,
        allowed_types: &[String],
    ) -> Option<Candidate> {
        let overloaded = || {
            matches!(
                facts.answer(self.expression, Want::Operator),
                Some(Answer::Holds(true))
            )
        };
        let risky = match self.shape {
            Shape::Binary { lhs, rhs, .. }
                if is_allowed_at(facts, lhs, allowed_types)
                    || is_allowed_at(facts, rhs, allowed_types) =>
            {
                false
            },
            Shape::Negation { operand, .. } if is_allowed_at(facts, operand, allowed_types) => {
                false
            },
            Shape::OperatorMethod {
                receiver, argument, ..
            } if is_allowed_at(facts, receiver, allowed_types)
                || is_allowed_at(facts, argument, allowed_types) =>
            {
                false
            },
            Shape::OperatorMethod {
                receiver,
                argument,
                borrowed,
            } => operator_method(facts, self.expression, receiver, argument, borrowed)?,
            Shape::DivisionMethod { receiver } => {
                matches!(
                    facts.definition(self.expression),
                    Some(Definition::Method {
                        owner: Owner::NonAdt,
                        ..
                    })
                ) && matches!(
                    facts.answer(receiver, Want::Receiver),
                    Some(Answer::Type(Type::Integer(_)))
                ) && matches!(
                    facts.answer(self.diagnostic_span(), Want::DirectConstant),
                    Some(Answer::Constant(Constant::Runtime | Constant::Integer(0)))
                )
            },
            Shape::MacroExpansion => facts.expansion(self.expression).is_some_and(|expansion| {
                expansion
                    .arithmetic
                    .iter()
                    .any(|operation| template_arithmetic_risk(operation, allowed_types))
            }),
            Shape::Binary { op, .. }
                if let Some(risky) = unsigned_risk(facts, self.expression, op) =>
            {
                risky
            },
            Shape::Binary { op, lhs, rhs, .. } => {
                let left = facts.type_of(lhs)?;
                let right = facts.type_of(rhs)?;
                match (base(left), base(right)) {
                    (Type::Float(a), Type::Float(b))
                        if a == b
                            && matches!(a.as_str(), "f16" | "f128")
                            && matches!(
                                op,
                                ArithOp::Add
                                    | ArithOp::Sub
                                    | ArithOp::Mul
                                    | ArithOp::Div
                                    | ArithOp::Rem
                            ) =>
                    {
                        true
                    },
                    (Type::Integer(a), Type::Integer(b))
                        if a == b && !matches!(op, ArithOp::Shl | ArithOp::Shr) =>
                    {
                        let x = facts.constant(lhs)?;
                        let y = facts.constant(rhs)?;
                        let borrowed = matches!(left, Type::Reference(_))
                            || matches!(right, Type::Reference(_));
                        (borrowed && matches!((x, y), (Constant::Integer(_), Constant::Integer(_))))
                            || risky(op, x, y)
                    },
                    (a, b)
                        if matches!(op, ArithOp::Div | ArithOp::Rem)
                            && wrapping_integer(a)
                                .is_some_and(|name| wrapping_integer(b) == Some(name)) =>
                    {
                        overloaded()
                    },
                    (a, b) => {
                        self.placement == Placement::Root
                            && (custom(a) || custom(b))
                            && overloaded()
                    },
                }
            },
            Shape::Negation {
                operand,
                dereferenced,
            } => {
                let ty = base(facts.type_of(operand)?);
                let from_box = dereferenced.is_some_and(|span| {
                    matches!(
                        facts.type_of(span),
                        Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "boxed::Box"
                    )
                });
                let root = self.placement == Placement::Root;
                (root && custom(ty) && overloaded())
                    || (matches!(ty, Type::Integer(name) if name.starts_with('i'))
                        && (from_box || (root && facts.constant(operand)? == Constant::Runtime)))
            },
        };
        risky.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "arithmetic operation that can potentially result in unexpected side-effects",
        })
    }

    /// Check operations in syntax preorder. A reported operation covers its operands.
    pub fn checks<'a>(
        operations: impl Iterator<Item = &'a Self> + 'a,
        facts: &'a Facts,
        allowed_types: &'a [String],
    ) -> impl Iterator<Item = Candidate> + 'a {
        let mut covered: Option<TextRange> = None;
        operations.filter_map(move |operation| {
            if covered.is_some_and(|outer| outer.contains_range(operation.range)) {
                return None;
            }
            let candidate = operation.check_with_allowed_types(facts, allowed_types)?;
            covered = Some(candidate.range);
            Some(candidate)
        })
    }
}

fn is_allowed_type(ty: &Type, allowed_types: &[String]) -> bool {
    let name = match base(ty) {
        Type::Integer(name) | Type::Float(name) => name.as_str(),
        Type::Adt { path, .. } => path.as_str(),
        Type::Reference(_) | Type::Never | Type::EmptyEnum | Type::Other | Type::Unknown => {
            return false;
        },
    };
    allowed_types.iter().any(|allowed| allowed == name)
}

fn is_allowed_at(facts: &Facts, span: Span, allowed_types: &[String]) -> bool {
    !allowed_types.is_empty()
        && facts
            .type_of(span)
            .is_some_and(|ty| is_allowed_type(ty, allowed_types))
}

fn template_arithmetic_risk(operation: &TemplateArithmetic, allowed_types: &[String]) -> bool {
    if operation.constant_context
        || is_allowed_type(&operation.left, allowed_types)
        || is_allowed_type(&operation.right, allowed_types)
    {
        return false;
    }
    let left_type = base(&operation.left);
    let right_type = base(&operation.right);
    let op = match operation.op {
        TemplateArithmeticOp::Add => ArithOp::Add,
        TemplateArithmeticOp::Sub => ArithOp::Sub,
        TemplateArithmeticOp::Mul => ArithOp::Mul,
        TemplateArithmeticOp::Div => ArithOp::Div,
        TemplateArithmeticOp::Rem => ArithOp::Rem,
    };
    match (left_type, right_type) {
        (Type::Integer(left), Type::Integer(right)) if left == right => {
            let (Ok(left), Ok(right)) = (&operation.left_constant, &operation.right_constant)
            else {
                return false;
            };
            risky(op, *left, *right)
        },
        (Type::Float(left), Type::Float(right))
            if left == right && matches!(left.as_str(), "f16" | "f128") =>
        {
            true
        },
        (left, right) if operation.overloaded => custom(left) || custom(right),
        _ => false,
    }
}

fn operator_method(
    facts: &Facts,
    call: Span,
    receiver: Span,
    argument: Span,
    borrowed: bool,
) -> Option<bool> {
    if !matches!(
        facts.definition(call)?,
        Definition::Method {
            owner: Owner::CoreIntegerOperator,
            ..
        }
    ) {
        return Some(false);
    }
    let Answer::Constant(direct) = facts.answer(receiver, Want::DirectConstant)? else {
        return None;
    };
    if matches!(direct, Constant::Integer(_)) {
        return Some(false);
    }
    // The impl proves the adjusted receiver is integral. An autoderef through
    // a wrapper such as Box does not get the written integer's constant exemptions.
    if !matches!(base(facts.type_of(receiver)?), Type::Integer(_)) {
        return Some(true);
    }
    Some(
        match (facts.constant(receiver)?, facts.constant(argument)?) {
            (Constant::Integer(_), Constant::Integer(_)) => borrowed,
            (Constant::Integer(0), _) | (_, Constant::Integer(0)) => false,
            _ => true,
        },
    )
}

fn unsigned_risk(facts: &Facts, expression: Span, op: ArithOp) -> Option<bool> {
    use UnsignedOperand::{Exact, OpaqueCall, Runtime, WidenedFrom};
    let combine: fn(u128, u128) -> Option<u128> = match op {
        ArithOp::Add => u128::checked_add,
        ArithOp::Mul => u128::checked_mul,
        ArithOp::Sub
        | ArithOp::Div
        | ArithOp::Rem
        | ArithOp::Shl
        | ArithOp::Shr
        | ArithOp::BitXor
        | ArithOp::BitOr
        | ArithOp::BitAnd => return None,
    };
    let Answer::UnsignedOperands(Some(UnsignedOperands { width, left, right })) =
        facts.answer(expression, Want::UnsignedOperands)?
    else {
        return None;
    };
    let maximum = width.maximum();
    let (value, bound) = match (*left, *right) {
        (Exact(value), WidenedFrom(source)) | (WidenedFrom(source), Exact(value)) => {
            (value, source.maximum())
        },
        (Exact(value), OpaqueCall) | (OpaqueCall, Exact(value)) => (value, maximum),
        (Runtime | OpaqueCall | WidenedFrom(_), OpaqueCall | WidenedFrom(_))
        | (OpaqueCall | WidenedFrom(_), Runtime) => return Some(true),
        _ => return None,
    };
    Some(combine(value, bound).is_none_or(|result| result > maximum))
}

fn base(mut ty: &Type) -> &Type {
    while let Type::Reference(inner) = ty {
        ty = inner;
    }
    ty
}

fn wrapping_integer(ty: &Type) -> Option<&str> {
    if let Type::Adt {
        origin: Origin::Builtin,
        path,
        arguments,
    } = ty
        && path == "num::wrapping::Wrapping"
        && let [Type::Integer(name)] = arguments.as_slice()
    {
        return Some(name);
    }
    None
}

fn custom(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Adt {
            origin: Origin::Local | Origin::Dependency,
            ..
        }
    )
}

/// An unknown value is never reported.
fn risky(op: ArithOp, left: Constant, right: Constant) -> bool {
    let (constant, divisor_is_runtime) = match (left, right) {
        (Constant::Unknown, _)
        | (_, Constant::Unknown)
        | (Constant::Integer(_), Constant::Integer(_)) => return false,
        (Constant::Runtime, Constant::Runtime) => {
            return matches!(
                op,
                ArithOp::Add | ArithOp::Sub | ArithOp::Mul | ArithOp::Div | ArithOp::Rem
            );
        },
        (Constant::Runtime, Constant::Integer(n)) => (n, false),
        (Constant::Integer(n), Constant::Runtime) => (n, true),
    };
    match op {
        ArithOp::Add | ArithOp::Sub => constant != 0,
        ArithOp::Mul => !matches!(constant, -1..=1),
        ArithOp::Div | ArithOp::Rem => divisor_is_runtime || constant == 0,
        ArithOp::Shl | ArithOp::Shr | ArithOp::BitXor | ArithOp::BitOr | ArithOp::BitAnd => false,
    }
}

#[cfg(test)]
#[path = "tests/arithmetic_side_effects.rs"]
mod tests;
