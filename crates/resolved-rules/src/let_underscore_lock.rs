use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};
use crate::synchronization_types::span;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::let_underscore_lock",
    groups: &["clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

const PARKING_GUARDS: &[&str] = &[
    "lock_api::mutex::MutexGuard",
    "lock_api::rwlock::RwLockReadGuard",
    "lock_api::rwlock::RwLockWriteGuard",
];

pub struct Site {
    pub range: TextRange,
    value: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let local = ast::LetStmt::cast(node.clone())?;
        let pattern = local.pat()?;
        if pattern.syntax().text().to_string() != "_" {
            return None;
        }
        let value = local.initializer()?;
        Some(Self {
            range: local.syntax().text_range(),
            value: value.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: span(self.value),
            want: Want::Type,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ty = facts.type_of(span(self.value))?;
        contains_parking_guard(ty).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "non-binding `let` on a synchronization lock",
        })
    }
}

fn contains_parking_guard(ty: &Type) -> bool {
    match ty {
        Type::Adt {
            origin,
            path,
            arguments,
        } => {
            (*origin == Origin::Dependency
                && PARKING_GUARDS.iter().any(|guard| path.ends_with(guard)))
                || arguments.iter().any(contains_parking_guard)
        },
        Type::Reference(inner) => contains_parking_guard(inner),
        Type::Integer(_)
        | Type::Float(_)
        | Type::Never
        | Type::EmptyEnum
        | Type::Other
        | Type::Unknown => false,
    }
}

#[cfg(test)]
#[path = "tests/let_underscore_lock.rs"]
mod tests;
