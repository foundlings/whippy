use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};
use crate::synchronization_types::{RWLOCK_TYPES, is_builtin_type_in, span};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::readonly_write_lock",
    groups: &["clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    read_only: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "write" {
            return None;
        }
        let unwrap = call.syntax().parent().and_then(ast::MethodCallExpr::cast)?;
        if unwrap.name_ref()?.text() != "unwrap"
            || !unwrap
                .receiver()?
                .syntax()
                .text_range()
                .contains_range(call.syntax().text_range())
        {
            return None;
        }
        let local = unwrap.syntax().ancestors().find_map(ast::LetStmt::cast)?;
        let pattern = local.pat()?;
        let name = pattern.syntax().text().to_string();
        let Some(name) = name.split_whitespace().last() else {
            return None;
        };
        if name.starts_with('_') {
            return None;
        }
        let list = local.syntax().ancestors().find_map(ast::StmtList::cast)?;
        let shadows = list
            .syntax()
            .descendants()
            .filter_map(ast::LetStmt::cast)
            .any(|other| {
                other.syntax() != local.syntax()
                    && other.pat().is_some_and(|pat| {
                        pat.syntax().text().to_string().split_whitespace().last() == Some(name)
                    })
            });
        if shadows {
            return None;
        }
        let mut read_only = true;
        for path in list.syntax().descendants().filter_map(ast::PathExpr::cast) {
            if path
                .path()
                .is_none_or(|path| path.syntax().text().to_string() != name)
            {
                continue;
            }
            let mut read_expression = false;
            let mut parent = path.syntax().parent();
            if let Some(prefix) = parent
                .as_ref()
                .and_then(|node| ast::PrefixExpr::cast(node.clone()))
            {
                if prefix.op_kind() == Some(ast::UnaryOp::Deref) {
                    read_expression = true;
                    parent = prefix.syntax().parent();
                }
            }
            if let Some(borrow) = parent
                .as_ref()
                .and_then(|node| ast::RefExpr::cast(node.clone()))
            {
                read_expression = borrow.mut_token().is_none();
            }
            if let Some(binary) = parent
                .as_ref()
                .and_then(|node| ast::BinExpr::cast(node.clone()))
                && matches!(binary.op_kind(), Some(ast::BinaryOp::Assignment { .. }))
                && binary.lhs().is_some_and(|left| {
                    left.syntax()
                        .text_range()
                        .contains_range(path.syntax().text_range())
                })
            {
                read_expression = false;
            }
            if !read_expression {
                read_only = false;
            }
        }
        Some(Self {
            range: call.syntax().text_range(),
            receiver: call.receiver()?.syntax().text_range(),
            read_only,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: span(self.receiver),
            want: Want::Type,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (self.read_only && is_builtin_type_in(facts, self.receiver, RWLOCK_TYPES)).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "this write lock is used only for reading",
            },
        )
    }
}

#[cfg(test)]
#[path = "tests/readonly_write_lock.rs"]
mod tests;
