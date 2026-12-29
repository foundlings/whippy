use ra_ap_syntax::{AstNode, Edition, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};
use crate::synchronization_types::{MUTEX_TYPES, is_builtin_type_in, span};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::if_let_mutex",
    groups: &["clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

pub struct Site {
    pub range: TextRange,
    first: TextRange,
    repeated: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode, edition: Edition) -> Option<Self> {
        if edition.at_least_2024() {
            return None;
        }
        let branch = ast::IfExpr::cast(node.clone())?;
        branch.else_branch()?;
        let ast::Expr::LetExpr(condition) = branch.condition()? else {
            return None;
        };
        let condition_end = condition.syntax().text_range().end();
        let initial = lock_receivers(condition.expr()?.syntax())?;
        let identity = initial.syntax().text().to_string();
        let repeated = branch
            .syntax()
            .descendants()
            .filter_map(ast::MethodCallExpr::cast)
            .filter(|call| call.name_ref().is_some_and(|name| name.text() == "lock"))
            .filter(|call| outside_closure(call.syntax(), branch.syntax()))
            .filter(|call| call.syntax().text_range().start() > condition_end)
            .filter_map(|call| call.receiver())
            .find(|receiver| receiver.syntax().text().to_string() == identity)?;
        Some(Self {
            range: branch.syntax().text_range(),
            first: initial.syntax().text_range(),
            repeated: repeated.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn questions(&self) -> [Ask; 2] {
        [
            Ask {
                span: span(self.first),
                want: Want::Type,
            },
            Ask {
                span: span(self.repeated),
                want: Want::Type,
            },
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (is_builtin_type_in(facts, self.first, MUTEX_TYPES)
            && is_builtin_type_in(facts, self.repeated, MUTEX_TYPES))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "calling `Mutex::lock` inside the scope of another `Mutex::lock` causes a deadlock",
            })
    }
}

fn lock_receivers(node: &SyntaxNode) -> Option<ast::Expr> {
    node.descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter(|call| call.name_ref().is_some_and(|name| name.text() == "lock"))
        .filter(|call| outside_closure(call.syntax(), node))
        .find_map(|call| call.receiver())
}

fn outside_closure(call: &SyntaxNode, root: &SyntaxNode) -> bool {
    !call
        .ancestors()
        .take_while(|ancestor| ancestor != root)
        .any(|ancestor| ast::ClosureExpr::can_cast(ancestor.kind()))
}

#[cfg(test)]
#[path = "tests/if_let_mutex.rs"]
mod tests;
