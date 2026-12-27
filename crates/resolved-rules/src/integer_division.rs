use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Origin, Type, Want};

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
            range: node
                .ancestors()
                .skip(1)
                .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
                .last()
                .map_or_else(
                    || crate::code_range(node),
                    |outer| crate::code_range(&outer),
                ),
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
            .then(|| candidate(self.range))
    }
}

/// The core assertion name can be shadowed. Ask the worker to resolve it and
/// verify operand types and source provenance before reporting any divisions.
#[derive(Clone, Copy)]
pub struct Assertion {
    pub range: TextRange,
}

impl Assertion {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MacroCall::cast(node.clone())?;
        if call.path()?.segment()?.name_ref()?.text() != "debug_assert_eq"
            || !call
                .token_tree()?
                .syntax()
                .descendants_with_tokens()
                .any(|element| {
                    element
                        .as_token()
                        .is_some_and(|token| token.kind() == ra_ap_syntax::SyntaxKind::SLASH)
                })
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(self) -> Ask {
        ask(self.range, Want::AssertionDivisions)
    }

    pub fn check(self, facts: &Facts) -> impl Iterator<Item = Candidate> {
        let question = self.question();
        let spans = if let Some(Answer::Spans(spans)) = facts.answer(question.span, question.want) {
            spans.as_slice()
        } else {
            &[]
        };
        spans
            .iter()
            .map(|span| TextRange::new(span.start.into(), span.end.into()))
            .filter(move |range| self.range.contains_range(*range))
            .map(candidate)
    }
}

fn candidate(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "integer division may lose precision",
    }
}

fn primitive_integer(ty: &Type) -> bool {
    match ty {
        Type::Integer(_) => true,
        Type::Reference(_)
        | Type::Float(_)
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
