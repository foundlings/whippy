use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::zero_divided_by_zero",
    groups: &["clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let binary = ast::BinExpr::cast(node.clone())?;
    if binary.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Div) {
        return None;
    }
    let left = float_literal(binary.lhs()?)?;
    let right = float_literal(binary.rhs()?)?;
    let width = match (left.width, right.width) {
        (Some(left), Some(right)) if left != right => return None,
        (Some(width), _) | (_, Some(width)) => width,
        (None, None) => Width::Double,
    };
    if !left.is_zero(width) || !right.is_zero(width) {
        return None;
    }
    let range = node
        .ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last()
        .map_or_else(|| crate::item_span(node), |outer| crate::item_span(&outer))?;
    Some(Candidate {
        lint: &LINT,
        range,
        message: "constant division of `0.0` with `0.0` will always result in NaN",
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Width {
    Single,
    Double,
}

struct FloatLiteral {
    digits: String,
    width: Option<Width>,
}

impl FloatLiteral {
    fn is_zero(&self, width: Width) -> bool {
        match width {
            Width::Single => self
                .digits
                .parse::<f32>()
                .is_ok_and(|value| value == 0.0_f32),
            Width::Double => self
                .digits
                .parse::<f64>()
                .is_ok_and(|value| value == 0.0_f64),
        }
    }
}

fn float_literal(mut expression: ast::Expr) -> Option<FloatLiteral> {
    while let ast::Expr::ParenExpr(paren) = expression {
        expression = paren.expr()?;
    }
    let ast::Expr::Literal(literal) = expression else {
        return None;
    };
    let (digits, suffix) = match literal.kind() {
        ast::LiteralKind::FloatNumber(number) => {
            (number.value_string(), number.suffix().map(str::to_owned))
        },
        ast::LiteralKind::IntNumber(number) => {
            if number.radix() != ast::Radix::Decimal {
                return None;
            }
            (number.value_string(), Some(number.suffix()?.to_owned()))
        },
        ast::LiteralKind::Bool(_)
        | ast::LiteralKind::Byte(_)
        | ast::LiteralKind::ByteString(_)
        | ast::LiteralKind::Char(_)
        | ast::LiteralKind::CString(_)
        | ast::LiteralKind::String(_) => return None,
    };
    let width = match suffix.as_deref() {
        Some("f32") => Some(Width::Single),
        Some("f64") => Some(Width::Double),
        None => None,
        Some(_) => return None,
    };
    Some(FloatLiteral { digits, width })
}

#[cfg(test)]
#[path = "tests/zero_divided_by_zero.rs"]
mod tests;
