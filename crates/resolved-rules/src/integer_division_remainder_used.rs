//! Integer division and remainder operations prohibited by the restriction lint.
use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::integer_division_remainder_used",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Operation {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
    operator: Operator,
}

#[derive(Clone, Copy)]
enum Operator {
    Divide,
    Remainder,
    DivideAssign,
    RemainderAssign,
}

impl Operation {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        let operator = match binary.op_kind()? {
            ast::BinaryOp::ArithOp(ast::ArithOp::Div) => Operator::Divide,
            ast::BinaryOp::ArithOp(ast::ArithOp::Rem) => Operator::Remainder,
            ast::BinaryOp::Assignment {
                op: Some(ast::ArithOp::Div),
            } => Operator::DivideAssign,
            ast::BinaryOp::Assignment {
                op: Some(ast::ArithOp::Rem),
            } => Operator::RemainderAssign,
            _ => return None,
        };
        if node
            .ancestors()
            .any(|ancestor| ast::MacroRules::can_cast(ancestor.kind()))
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            left: binary.lhs()?.syntax().text_range(),
            right: binary.rhs()?.syntax().text_range(),
            operator,
        })
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 2] {
        [ask(self.left, Want::Type), ask(self.right, Want::Type)]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let [left, right] = self.asks();
        let left = facts.type_of(left.span)?;
        let right = facts.type_of(right.span)?;
        (primitive_integer(left) && primitive_integer(right)).then(|| Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.operator {
                Operator::Divide => "use of `/` has been disallowed in this context",
                Operator::Remainder => "use of `%` has been disallowed in this context",
                Operator::DivideAssign => "use of `/=` has been disallowed in this context",
                Operator::RemainderAssign => "use of `%=` has been disallowed in this context",
            },
        })
    }
}

fn primitive_integer(ty: &Type) -> bool {
    match ty {
        Type::Reference(inner) => primitive_integer(inner),
        Type::Integer(_) => true,
        Type::Float(_)
        | Type::Adt { .. }
        | Type::Never
        | Type::EmptyEnum
        | Type::Other
        | Type::Unknown => false,
    }
}

#[cfg(test)]
#[path = "tests/integer_division_remainder_used.rs"]
mod tests;
