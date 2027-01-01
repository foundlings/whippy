//! `clippy::float_arithmetic` for written primitive floating-point operators.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast::{self, ArithOp, BinaryOp, UnaryOp}};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Span, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::float_arithmetic",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Operation {
    pub range: TextRange,
    operands: Operands,
}

#[derive(Clone, Copy)]
enum Operands {
    Binary(Span, Span),
    Negation(Span, bool),
}

fn span(node: &SyntaxNode) -> Span {
    let range = node.text_range();
    Span { start: range.start().into(), end: range.end().into() }
}

fn arithmetic(node: &ast::BinExpr) -> bool {
    matches!(node.op_kind(), Some(BinaryOp::ArithOp(ArithOp::Add | ArithOp::Sub | ArithOp::Mul | ArithOp::Div | ArithOp::Rem))
        | Some(BinaryOp::Assignment { op: Some(ArithOp::Add | ArithOp::Sub | ArithOp::Mul | ArithOp::Div | ArithOp::Rem) }))
}

fn constant_float_expression(expr: &ast::Expr) -> bool {
    match expr {
        ast::Expr::ParenExpr(paren) => paren.expr().is_some_and(|inner| constant_float_expression(&inner)),
        ast::Expr::Literal(literal) => matches!(literal.kind(), ast::LiteralKind::FloatNumber(_)),
        ast::Expr::BinExpr(bin) if arithmetic(&bin) => {
            bin.lhs().is_some_and(|lhs| constant_float_expression(&lhs))
                && bin.rhs().is_some_and(|rhs| constant_float_expression(&rhs))
        },
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(UnaryOp::Neg) => {
            prefix.expr().is_some_and(|inner| constant_float_expression(&inner))
        },
        _ => false,
    }
}

fn in_constant_body(node: &SyntaxNode) -> bool {
    node.ancestors().skip(1).any(|parent| {
        matches!(parent.kind(),
            ra_ap_syntax::SyntaxKind::CONST | ra_ap_syntax::SyntaxKind::STATIC
                | ra_ap_syntax::SyntaxKind::CONST_ARG | ra_ap_syntax::SyntaxKind::ARRAY_TYPE
                | ra_ap_syntax::SyntaxKind::VARIANT)
            || (parent.kind() == ra_ap_syntax::SyntaxKind::BLOCK_EXPR
                && parent.children_with_tokens().any(|token| token.kind() == ra_ap_syntax::SyntaxKind::CONST_KW))
    })
}

fn base(mut ty: &Type) -> &Type {
    while let Type::Reference(inner) = ty { ty = inner; }
    ty
}

impl Operation {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if in_constant_body(node) { return None; }
        let operands = if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            if !arithmetic(&binary) { return None; }
            Operands::Binary(span(binary.lhs()?.syntax()), span(binary.rhs()?.syntax()))
        } else if let Some(prefix) = ast::PrefixExpr::cast(node.clone()) {
            if prefix.op_kind() != Some(UnaryOp::Neg) { return None; }
            let operand = prefix.expr()?;
            Operands::Negation(span(operand.syntax()), constant_float_expression(&operand))
        } else { return None; };
        Some(Self { range: node.text_range(), operands })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        match self.operands {
            Operands::Binary(left, right) => vec![Ask { span: left, want: Want::Type }, Ask { span: right, want: Want::Type }],
            Operands::Negation(operand, _) => vec![
                Ask { span: operand, want: Want::Type },
                Ask { span: operand, want: Want::Constant },
                Ask { span: operand, want: Want::DirectConstant },
            ],
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let reports = match self.operands {
            Operands::Binary(left, right) => {
                let left = facts.type_of(left).map(base)?;
                let right = facts.type_of(right).map(base)?;
                matches!((left, right), (Type::Float(a), Type::Float(b)) if a == b)
            },
            Operands::Negation(operand, constant_expression) => {
                let nonconstant = match (
                    facts.answer(operand, Want::Constant),
                    facts.answer(operand, Want::DirectConstant),
                ) {
                    (Some(Answer::Constant(Constant::Runtime)), _) => true,
                    (Some(Answer::Constant(Constant::Unknown)), Some(Answer::Constant(Constant::Unknown))) => true,
                    _ => false,
                };
                !constant_expression
                    && facts.type_of(operand).is_some_and(|ty| matches!(ty, Type::Float(_)))
                    && nonconstant
            },
        };
        reports.then_some(Candidate { lint: &LINT, range: self.range, message: "floating-point arithmetic" })
    }

    pub fn checks<'a>(
        operations: impl Iterator<Item = &'a Self> + 'a,
        facts: &'a Facts,
    ) -> impl Iterator<Item = Candidate> + 'a {
        let mut covered: Option<TextRange> = None;
        operations.filter_map(move |operation| {
            if covered.is_some_and(|outer| outer.contains_range(operation.range)) { return None; }
            let candidate = operation.check(facts)?;
            covered = Some(candidate.range);
            Some(candidate)
        })
    }
}
