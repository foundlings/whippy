//! `clippy::arithmetic_side_effects` for primitive integers in direct runtime code.
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, HasAttrs, UnaryOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Constant, Facts, Span, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::arithmetic_side_effects",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
enum Shape {
    Binary { op: ArithOp, lhs: Span, rhs: Span },
    Negation { operand: Span },
}

/// One operation the lint can apply to, before any type is known.
#[derive(Clone, Copy)]
pub struct Operation {
    pub range: TextRange,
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

/// Constant contexts are the compiler's, and only the outermost operation of a chain counts.
fn covered(node: &SyntaxNode) -> bool {
    node.ancestors().skip(1).any(|parent| {
        matches!(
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
            || ast::BinExpr::cast(parent).is_some_and(|outer| operator(&outer).is_some())
    })
}

impl Operation {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let shape = if let Some(bin) = ast::BinExpr::cast(node.clone()) {
            let op = operator(&bin)?;
            if matches!(
                op,
                ArithOp::Shl | ArithOp::Shr | ArithOp::BitXor | ArithOp::BitOr | ArithOp::BitAnd
            ) {
                return None;
            }
            Shape::Binary {
                op,
                lhs: span(bin.lhs()?.syntax()),
                rhs: span(bin.rhs()?.syntax()),
            }
        } else {
            let prefix = ast::PrefixExpr::cast(node.clone())?;
            if prefix.op_kind() != Some(UnaryOp::Neg) {
                return None;
            }
            Shape::Negation {
                operand: span(prefix.expr()?.syntax()),
            }
        };
        if covered(node) || in_test_function(node) {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            shape,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let spans = match self.shape {
            Shape::Binary { lhs, rhs, .. } => vec![lhs, rhs],
            Shape::Negation { operand } => vec![operand],
        };
        spans
            .into_iter()
            .flat_map(|span| [Want::Type, Want::Constant].map(|want| Ask { span, want }))
            .collect()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let risky = match self.shape {
            Shape::Binary { op, lhs, rhs } => {
                let (Some(Type::Integer(left)), Some(Type::Integer(right))) =
                    (facts.type_of(lhs), facts.type_of(rhs))
                else {
                    return None;
                };
                left == right && risky(op, facts.constant(lhs)?, facts.constant(rhs)?)
            },
            Shape::Negation { operand } => {
                matches!(facts.type_of(operand), Some(Type::Integer(name)) if name.starts_with('i'))
                    && facts.constant(operand)? == Constant::Runtime
            },
        };
        risky.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "arithmetic operation that can potentially result in unexpected side-effects",
        })
    }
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
