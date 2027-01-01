use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, AnyBorrow, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::coerce_container_to_any",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
    operand: String,
    direct_borrow: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::Expr::cast(node.clone())?;
        if !matches!(expression, ast::Expr::PathExpr(_) | ast::Expr::RefExpr(_)) {
            return None;
        }
        if !supported_context(node) {
            return None;
        }
        let (operand, direct_borrow) = match &expression {
            ast::Expr::RefExpr(reference) => {
                let referent = reference.expr()?;
                let ast::Expr::PathExpr(path) = ungroup(referent)? else {
                    return None;
                };
                (path.syntax().text().to_string(), true)
            },
            ast::Expr::PathExpr(path) => {
                path.path()?.segment()?;
                (path.syntax().text().to_string(), false)
            },
            _ => return None,
        };
        let range = node.text_range();
        Some(Self {
            range,
            question: crate::ask(range, Want::BoxedAnyCoercion),
            operand,
            direct_borrow,
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let Answer::AnyBorrow(Some(kind)) = facts.answer(self.question.span, self.question.want)?
        else {
            return None;
        };
        let (message, prefix) = match kind {
            AnyBorrow::Shared => (
                "coercing `&std::boxed::Box<dyn std::any::Any>` to `&dyn Any`",
                "&*",
            ),
            AnyBorrow::MutableToShared => (
                "coercing `&mut std::boxed::Box<dyn std::any::Any>` to `&dyn Any`",
                "&*",
            ),
            AnyBorrow::Mutable => (
                "coercing `&mut std::boxed::Box<dyn std::any::Any>` to `&mut dyn Any`",
                "&mut *",
            ),
        };
        let replacement = if self.direct_borrow {
            format!("{prefix}{}", self.operand)
        } else if *kind == AnyBorrow::Mutable {
            format!("&mut **{}", self.operand)
        } else {
            format!("&**{}", self.operand)
        };
        Some((
            Candidate {
                range: self.range,
                lint: &LINT,
                message,
            },
            replacement,
        ))
    }
}

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr()?;
    }
    Some(expression)
}

fn supported_context(node: &SyntaxNode) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if let Some(binding) = ast::LetStmt::cast(parent.clone()) {
        return binding.ty().is_some();
    }
    ast::ArgList::cast(parent).is_some_and(|arguments| {
        arguments.syntax().parent().is_some_and(|owner| {
            ast::CallExpr::can_cast(owner.kind()) || ast::MethodCallExpr::can_cast(owner.kind())
        })
    })
}

#[cfg(test)]
#[path = "tests/coerce_container_to_any.rs"]
mod tests;
