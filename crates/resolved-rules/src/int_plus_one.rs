use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::int_plus_one",
    groups: &["clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Comparison {
    pub range: TextRange,
    primary: AdjustmentSite,
    alternative: Option<AdjustmentSite>,
}

#[derive(Clone, Copy)]
struct AdjustmentSite {
    operands: [TextRange; 2],
    other: TextRange,
}

#[derive(Clone, Copy)]
enum Adjustment {
    Increase,
    Decrease,
}

impl Comparison {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let comparison = ast::BinExpr::cast(node.clone())?;
        let ast::BinaryOp::CmpOp(ast::CmpOp::Ord {
            ordering,
            strict: false,
        }) = comparison.op_kind()?
        else {
            return None;
        };
        let left = comparison.lhs()?;
        let right = comparison.rhs()?;
        let (lower, upper) = match ordering {
            ast::Ordering::Less => (left, right),
            ast::Ordering::Greater => (right, left),
        };
        let increase = AdjustmentSite::lower(&lower, &upper, Adjustment::Increase);
        let decrease = AdjustmentSite::lower(&upper, &lower, Adjustment::Decrease);
        let (primary, alternative) = match increase {
            Some(site) => (site, decrease),
            None => (decrease?, None),
        };
        Some(Self {
            range: crate::code_range(node),
            primary,
            alternative,
        })
    }

    pub fn asks(self) -> impl Iterator<Item = Ask> {
        self.primary
            .asks()
            .into_iter()
            .chain(self.alternative.into_iter().flat_map(AdjustmentSite::asks))
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        (self.primary.is_integer(facts)
            || self.alternative.is_some_and(|site| site.is_integer(facts)))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "unnecessary `>= y + 1` or `x - 1 >=`",
        })
    }
}

impl AdjustmentSite {
    fn lower(expression: &ast::Expr, other: &ast::Expr, direction: Adjustment) -> Option<Self> {
        Some(Self {
            operands: adjustment(expression, direction)?,
            other: other.syntax().text_range(),
        })
    }

    fn asks(self) -> [Ask; 3] {
        let [left, right] = self.operands;
        [
            crate::ask(left, Want::Type),
            crate::ask(right, Want::Type),
            crate::ask(self.other, Want::Type),
        ]
    }

    fn is_integer(self, facts: &Facts) -> bool {
        let [left, right, other] = self.asks();
        let Some(Type::Integer(name)) = facts.type_of(other.span) else {
            return false;
        };
        [left, right].into_iter().all(|question| {
            let ty = match facts.type_of(question.span) {
                Some(Type::Reference(inner)) => inner.as_ref(),
                Some(ty) => ty,
                None => return false,
            };
            matches!(ty, Type::Integer(operand) if operand == name)
        })
    }
}

fn adjustment(expression: &ast::Expr, direction: Adjustment) -> Option<[TextRange; 2]> {
    let ast::Expr::BinExpr(binary) = expression else {
        return None;
    };
    let left = binary.lhs()?;
    let right = binary.rhs()?;
    let matched = match (binary.op_kind()?, direction) {
        (ast::BinaryOp::ArithOp(ast::ArithOp::Add), Adjustment::Increase) => {
            one(&left) || one(&right)
        },
        (ast::BinaryOp::ArithOp(ast::ArithOp::Add), Adjustment::Decrease) => negative_one(&left),
        (ast::BinaryOp::ArithOp(ast::ArithOp::Sub), Adjustment::Decrease) => one(&right),
        _ => false,
    };
    matched.then(|| [left.syntax().text_range(), right.syntax().text_range()])
}

fn one(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::Literal(literal)
        if matches!(literal.kind(), ast::LiteralKind::IntNumber(number) if number.value() == Ok(1)))
}

fn negative_one(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::PrefixExpr(prefix)
        if prefix.op_kind() == Some(ast::UnaryOp::Neg) && prefix.expr().is_some_and(|inner| one(&inner)))
}

#[cfg(test)]
#[path = "tests/int_plus_one.rs"]
mod tests;
