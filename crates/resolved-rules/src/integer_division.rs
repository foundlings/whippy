use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::integer_division",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

/// A written binary division whose operand types are resolved in the worker.
#[derive(Clone, Copy)]
pub struct Division {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
}

impl Division {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        if binary.op_kind() != Some(ast::BinaryOp::ArithOp(ast::ArithOp::Div))
            || node.ancestors().any(|ancestor| {
                ast::MacroRules::can_cast(ancestor.kind())
                    || ast::MacroCall::can_cast(ancestor.kind())
            })
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            left: binary.lhs()?.syntax().text_range(),
            right: binary.rhs()?.syntax().text_range(),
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
        (primitive_integer(left) && (primitive_integer(right) || standard_nonzero(right)))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "integer division may lose precision",
            })
    }
}

fn primitive_integer(ty: &Type) -> bool {
    match ty {
        Type::Integer(_) => true,
        Type::Reference(_) => false,
        Type::Float(_)
        | Type::Adt { .. }
        | Type::Never
        | Type::EmptyEnum
        | Type::Other
        | Type::Unknown => false,
    }
}

fn standard_nonzero(ty: &Type) -> bool {
    let Type::Adt {
        origin,
        path,
        arguments,
    } = ty
    else {
        return false;
    };
    *origin == Origin::Builtin
        && path == "num::nonzero::NonZero"
        && arguments.first().is_some_and(primitive_integer)
}

#[cfg(test)]
#[path = "tests/integer_division.rs"]
mod tests;
