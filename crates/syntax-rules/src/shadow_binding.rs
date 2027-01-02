//! Classify written local rebindings without rescanning preceding statements.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName},
};
use std::collections::HashMap;
use whippy_candidate::Candidate;

#[derive(Default)]
pub struct Bindings {
    locals: HashMap<(TextRange, String), Vec<TextRange>>,
}

enum Classification {
    Same,
    Reuse,
    Unrelated,
}

fn binding_names(node: &SyntaxNode) -> impl Iterator<Item = ast::Name> {
    node.descendants()
        .filter_map(ast::IdentPat::cast)
        .filter_map(|pat| pat.name())
}

fn parameter_or_arm(node: &SyntaxNode, name: &str) -> bool {
    for owner in node.ancestors().skip(1) {
        let params = if let Some(function) = ast::Fn::cast(owner.clone()) {
            return function
                .param_list()
                .is_some_and(|list| binding_names(list.syntax()).any(|n| n.text() == name));
        } else if let Some(closure) = ast::ClosureExpr::cast(owner.clone()) {
            closure.param_list().map(|list| list.syntax().clone())
        } else if let Some(arm) = ast::MatchArm::cast(owner.clone()) {
            arm.pat().map(|pat| pat.syntax().clone())
        } else {
            None
        };
        if params.is_some_and(|pat| binding_names(&pat).any(|n| n.text() == name)) {
            return true;
        }
    }
    false
}

fn same(mut expr: ast::Expr, name: &str) -> bool {
    loop {
        let next = match expr {
            ast::Expr::ParenExpr(paren) => paren.expr(),
            ast::Expr::RefExpr(reference) => reference.expr(),
            ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
                prefix.expr()
            },
            ast::Expr::PathExpr(path) => return path.syntax().text() == name,
            _ => return false,
        };
        let Some(inner) = next else { return false };
        expr = inner;
    }
}

impl Bindings {
    pub fn check(&mut self, node: &SyntaxNode) -> Option<(Candidate, String)> {
        if ast::LetStmt::can_cast(node.kind()) {
            let statement = ast::LetStmt::cast(node.clone())?;
            let scope = ast::StmtList::cast(node.parent()?)?.syntax().text_range();
            let pattern = statement.pat()?;
            let mut names = binding_names(pattern.syntax());
            let ident = names.next()?;
            if names.next().is_some()
                || !matches!(pattern, ast::Pat::IdentPat(_) | ast::Pat::SlicePat(_))
            {
                return None;
            }
            let name = ident.text();
            let key = (scope, name.to_owned());
            let history = self.locals.entry(key).or_default();
            if history.is_empty() && !parameter_or_arm(node, name) {
                history.push(node.text_range());
                return None;
            }
            history.push(node.text_range());
            let init = statement.initializer()?;
            let class = if matches!(pattern, ast::Pat::IdentPat(_)) && same(init.clone(), name) {
                Classification::Same
            } else if init
                .syntax()
                .descendants()
                .filter_map(ast::PathExpr::cast)
                .any(|path| path.syntax().text() == name)
            {
                Classification::Reuse
            } else {
                Classification::Unrelated
            };
            return finding(&ident, &init, class);
        }
        self.pattern_binding(node)
    }

    fn pattern_binding(&self, node: &SyntaxNode) -> Option<(Candidate, String)> {
        let (pattern, initializer, closure_binding) = if let Some(arm) = ast::MatchArm::cast(node.clone()) {
            let matching = node.ancestors().find_map(ast::MatchExpr::cast)?;
            (arm.pat()?, matching.expr()?, false)
        } else if let Some(condition) = ast::LetExpr::cast(node.clone()) {
            (condition.pat()?, condition.expr()?, false)
        } else if let Some(closure) = ast::ClosureExpr::cast(node.clone()) {
            let initializer = node
                .ancestors()
                .skip(1)
                .find_map(ast::LetStmt::cast)?;
            let init = initializer.initializer()?;
            if init.syntax().text_range() != node.text_range() {
                return None;
            }
            let mut params = closure.param_list()?.params();
            let param = params.next()?;
            if params.next().is_some() {
                return None;
            }
            let pattern = param.pat()?;
            if !matches!(pattern, ast::Pat::SlicePat(_)) {
                return None;
            }
            (pattern, init, true)
        } else {
            return None;
        };
        let mut names = binding_names(pattern.syntax());
        let ident = names.next()?;
        if names.next().is_some() {
            return None;
        }
        if !closure_binding
            && !pattern
                .syntax()
                .parent()
                .is_some_and(|parent| parent.text().to_string().starts_with("Some("))
        {
            return None;
        }
        let scope = node.ancestors().find_map(ast::StmtList::cast)?.syntax().text_range();
        let previous = self.locals.get(&(scope, ident.text().to_owned()))?;
        let current_let = node.ancestors().find_map(ast::LetStmt::cast).filter(|statement| {
            statement
                .initializer()
                .is_some_and(|init| init.syntax().text_range().contains_range(node.text_range()))
                && statement.pat().is_some_and(|pat| {
                    binding_names(pat.syntax()).any(|name| name.text() == ident.text())
                })
        });
        let prior_exists = previous
            .iter()
            .rev()
            .skip(usize::from(current_let.is_some()))
            .next()
            .is_some();
        if !prior_exists {
            return None;
        }
        let class = if closure_binding {
            Classification::Unrelated
        } else if same(initializer.clone(), ident.text()) {
            Classification::Same
        } else if initializer
            .syntax()
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .any(|path| path.syntax().text() == ident.text())
        {
            Classification::Reuse
        } else {
            Classification::Unrelated
        };
        finding(&ident, &initializer, class)
    }
}

fn finding(
    ident: &ast::Name,
    init: &ast::Expr,
    class: Classification,
) -> Option<(Candidate, String)> {
    let binding = ast::IdentPat::cast(ident.syntax().parent()?)?;
    let pat = binding.syntax().text();
    let (lint, message) = match class {
        Classification::Same => (
            &crate::shadow_same::LINT,
            format!("`{pat}` is shadowed by itself in `{}`", init.syntax().text()),
        ),
        Classification::Reuse => (&crate::shadow_reuse::LINT, format!("`{pat}` is shadowed")),
        Classification::Unrelated => (
            &crate::shadow_unrelated::LINT,
            format!("`{pat}` shadows a previous, unrelated binding"),
        ),
    };
    Some((
        Candidate {
            lint,
            range: ident.syntax().text_range(),
            message: "shadowed binding",
        },
        message,
    ))
}

#[cfg(test)]
#[path = "tests/shadow_binding.rs"]
mod tests;
