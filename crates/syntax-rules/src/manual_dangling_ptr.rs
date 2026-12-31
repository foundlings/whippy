use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_dangling_ptr",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

/// Checks standard `align_of` casts to written primitive raw pointers.
#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let ast::Type::PtrType(pointer) = cast.ty()? else {
        return None;
    };
    if !matches!(
        pointer.ty()?.syntax().text().to_string().as_str(),
        "u8" | "i8"
            | "u16"
            | "i16"
            | "u32"
            | "i32"
            | "u64"
            | "i64"
            | "u128"
            | "i128"
            | "usize"
            | "isize"
            | "bool"
            | "char"
    ) {
        return None;
    }
    let expression = cast.expr()?;
    let pointee = pointer.ty()?.syntax().text().to_string().replace(' ', "");
    let aligned_call = ast::CallExpr::cast(expression.syntax().clone()).is_some_and(|call| {
        let Some(ast::Expr::PathExpr(path)) = call.expr() else {
            return false;
        };
        let path_text = path.syntax().text().to_string().replace(' ', "");
        let root = node
            .ancestors()
            .last()
            .map_or_default(|root| root.text().to_string());
        let standard = path_text.starts_with("std::mem::align_of::<")
            || path_text.starts_with("core::mem::align_of::<")
            || (path_text.starts_with("mem::align_of::<")
                && (root.contains("use std::mem")
                    || root.contains("use core::mem")
                    || root.contains("use std::mem::align_of")
                    || root.contains("use core::mem::align_of")));
        standard && path_text.contains(&format!("::<{pointee}>"))
    });
    if !aligned_call {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::tail_position::outer_parentheses(node).text_range(),
        message: "manual creation of a dangling pointer",
    })
}

#[derive(Clone, Copy)]
pub struct Site {
    question: Ask,
    range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let cast = ast::CastExpr::cast(node.clone())?;
        let ast::Type::PtrType(pointer) = cast.ty()? else {
            return None;
        };
        pointer.ty()?;
        let expression = cast.expr()?;
        let ast::Expr::Literal(literal) = expression else {
            return None;
        };
        let ast::LiteralKind::IntNumber(number) = literal.kind() else {
            return None;
        };
        let value = u64::try_from(number.value().ok()?).ok()?;
        if value == 0 || !super::msrv::supports_at(node, (1, 84)) {
            return None;
        }
        Some(Self {
            question: Ask {
                span: Span {
                    start: node.text_range().start().into(),
                    end: node.text_range().end().into(),
                },
                want: Want::PointeeAlignmentAtLeast(value),
            },
            range: crate::tail_position::outer_parentheses(node).text_range(),
        })
    }

    #[must_use]
    pub fn range(&self) -> TextRange {
        self.range
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.question.span, self.question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "manual creation of a dangling pointer",
            })
    }
}

#[path = "tests/manual_dangling_ptr.rs"]
#[cfg(test)]
mod tests;
