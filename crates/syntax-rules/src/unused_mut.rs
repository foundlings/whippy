//! A simple local binding has no directly visible mutable use.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unused_mut",
    groups: &["unused"],
    default: Level::Warn,
};

use ra_ap_syntax::TextSize;
use std::collections::HashMap;

struct Binding {
    name: ast::Name,
    keyword: TextRange,
    scope: TextRange,
}

impl Binding {
    fn lower(statement: &ast::LetStmt) -> Option<Self> {
        let ast::Pat::IdentPat(binding) = statement.pat()? else {
            return None;
        };
        if binding.pat().is_some()
            || binding.ref_token().is_some()
            || !matches!(
                statement.initializer()?,
                ast::Expr::Literal(_) | ast::Expr::ArrayExpr(_) | ast::Expr::TupleExpr(_)
            )
        {
            return None;
        }
        let keyword = binding.mut_token()?.text_range();
        let owner = ast::StmtList::cast(statement.syntax().parent()?)?;
        let scope = TextRange::new(
            statement.syntax().text_range().end(),
            owner.syntax().text_range().end(),
        );
        Some(Self {
            name: binding.name()?,
            keyword,
            scope,
        })
    }
}

/// The file walk visits scopes in source order. Keep potential writes only
/// while at least one earlier binding of the same name can be affected.
#[derive(Default)]
pub struct Sites {
    bindings: Vec<Binding>,
    writes: HashMap<String, Vec<TextSize>>,
}

impl Sites {
    pub fn observe(&mut self, node: &SyntaxNode) {
        if let Some(statement) = ast::LetStmt::cast(node.clone())
            && let Some(binding) = Binding::lower(&statement)
        {
            self.writes
                .entry(binding.name.text().to_owned())
                .or_default();
            self.bindings.push(binding);
        }
        if self.bindings.is_empty() {
            return;
        }
        crate::written_mutation::observe(node, |name| {
            if let Some(uses) = self.writes.get_mut(name) {
                uses.push(node.text_range().start());
            }
        });
    }

    pub fn finish(self, candidates: &mut Vec<Candidate>) {
        for binding in self.bindings {
            let Some(uses) = self.writes.get(binding.name.text()) else {
                continue;
            };
            let first = uses.partition_point(|at| *at < binding.scope.start());
            if !uses
                .get(first)
                .is_some_and(|at| binding.scope.contains(*at))
            {
                candidates.push(Candidate {
                    lint: &LINT,
                    range: binding.keyword,
                    message: "variable does not need to be mutable",
                });
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/unused_mut.rs"]
mod tests;
