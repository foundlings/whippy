use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Item, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::float_equality_without_abs",
    groups: &["clippy::suspicious", "clippy::default"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Comparison {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
    epsilon: TextRange,
}

impl Comparison {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let compare = ast::BinExpr::cast(node.clone())?;
        let ast::BinaryOp::CmpOp(ast::CmpOp::Ord {
            ordering,
            strict: true,
        }) = compare.op_kind()?
        else {
            return None;
        };
        let (difference, epsilon) = match ordering {
            ast::Ordering::Less => (compare.lhs()?, compare.rhs()?),
            ast::Ordering::Greater => (compare.rhs()?, compare.lhs()?),
        };
        let ast::Expr::PathExpr(epsilon) = unparenthesize(epsilon)? else {
            return None;
        };
        if epsilon.path()?.segment()?.name_ref()?.text() != "EPSILON" {
            return None;
        }
        let ast::Expr::BinExpr(difference) = unparenthesize(difference)? else {
            return None;
        };
        if difference.op_kind() != Some(ast::BinaryOp::ArithOp(ast::ArithOp::Sub)) {
            return None;
        }
        let outer = node
            .ancestors()
            .skip(1)
            .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
            .last();
        Some(Self {
            range: code_range(outer.as_ref().unwrap_or(node)),
            left: difference.lhs()?.syntax().text_range(),
            right: difference.rhs()?.syntax().text_range(),
            epsilon: epsilon.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 4] {
        [
            ask(self.left, Want::Type),
            ask(self.right, Want::Type),
            ask(self.epsilon, Want::Type),
            ask(self.epsilon, Want::Definition),
        ]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let [left, right, epsilon, definition] = self.asks();
        let epsilon_type = facts.type_of(epsilon.span)?;
        if facts.definition(definition.span) != Some(&Definition::Item(Item::PrimitiveFloatEpsilon))
            || !matches!(epsilon_type, Type::Float(_))
        {
            return None;
        }

        (facts.type_of(left.span) == Some(epsilon_type)
            && facts.type_of(right.span) == Some(epsilon_type))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "float equality check without `.abs()`",
        })
    }
}

fn unparenthesize(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr()?;
    }
    Some(expression)
}

#[cfg(test)]
#[path = "tests/float_equality_without_abs.rs"]
mod tests;
