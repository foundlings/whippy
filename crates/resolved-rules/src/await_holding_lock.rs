use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};
use crate::synchronization_types::{await_after, contains_builtin_type, span, type_of};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::await_holding_lock",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    value: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let local = ast::LetStmt::cast(node.clone())?;
        let value = local.initializer()?;
        let list = local.syntax().ancestors().find_map(ast::StmtList::cast)?;
        let visible_await = await_after(&list, local.syntax().text_range().end());
        visible_await.then_some(Self {
            range: local.syntax().text_range(),
            value: value.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask { span: span(self.value), want: Want::Type }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ty = type_of(facts, self.value)?;
        contains_builtin_type(ty, &["sync::MutexGuard", "sync::RwLockReadGuard", "sync::RwLockWriteGuard"])
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "this lock guard is held across an await point",
            })
    }
}

#[cfg(test)]
#[path = "tests/await_holding_lock.rs"]
mod tests;
