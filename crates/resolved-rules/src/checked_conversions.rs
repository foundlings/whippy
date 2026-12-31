//! Manual upper bounds for converting unsigned function parameters.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::checked_conversions",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

const UNSIGNED: [&str; 6] = ["u8", "u16", "u32", "u64", "u128", "usize"];
const INTEGERS: [&str; 12] = [
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
];

pub struct Site {
    pub range: TextRange,
    parameter: Ask,
    parameter_type: Ask,
    boundary: Ask,
    bound_type: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if in_const_context(node) {
            return None;
        }
        let comparison = ast::BinExpr::cast(node.clone())?;
        if comparison.op_token()?.text() != "<=" {
            return None;
        }
        let left = comparison.lhs()?;
        let right = comparison.rhs()?;
        if !matches!(left, ast::Expr::PathExpr(_)) {
            return None;
        }
        let boundary_range = maximum_cast(&right)?;
        let range = comparison.syntax().text_range();
        Some(Self {
            range,
            parameter: ask(left.syntax().text_range(), Want::Parameter),
            parameter_type: ask(left.syntax().text_range(), Want::Type),
            boundary: ask(boundary_range, Want::IntegerBoundary),
            bound_type: ask(right.syntax().text_range(), Want::Type),
        })
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 4] {
        [
            self.parameter,
            self.parameter_type,
            self.boundary,
            self.bound_type,
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if facts.answer(self.parameter.span, self.parameter.want) != Some(&Answer::Holds(true)) {
            return None;
        }
        let Type::Integer(parameter_type) = facts.type_of(self.parameter_type.span)? else {
            return None;
        };
        if !UNSIGNED.contains(&parameter_type.as_str()) {
            return None;
        }
        if facts.answer(self.boundary.span, self.boundary.want) != Some(&Answer::Holds(true)) {
            return None;
        }
        let Type::Integer(bound_type) = facts.type_of(self.bound_type.span)? else {
            return None;
        };
        (parameter_type == bound_type).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "checked cast can be simplified",
        })
    }
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        matches!(
            ancestor.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || ast::Fn::cast(ancestor.clone()).is_some_and(|function| {
            function
                .syntax()
                .children_with_tokens()
                .any(|child| child.kind() == SyntaxKind::CONST_KW)
        })
    })
}

fn ask(range: TextRange, want: Want) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want,
    }
}

fn maximum_cast(expression: &ast::Expr) -> Option<TextRange> {
    let ast::Expr::CastExpr(cast) = expression else {
        return None;
    };
    let target = cast.ty()?;
    let target_name = target.syntax().text().to_string();
    if !INTEGERS.contains(&target_name.as_str()) {
        return None;
    }
    let value = cast.expr()?;
    let compact = value
        .syntax()
        .text()
        .to_string()
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect::<String>();
    let (primitive, member) = compact.split_once("::")?;
    (INTEGERS.contains(&primitive) && (member == "MAX" || member == "max_value()"))
        .then_some(value.syntax().text_range())
}

#[cfg(test)]
#[path = "tests/checked_conversions.rs"]
mod tests;
