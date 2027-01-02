//! Classify written local rebindings without rescanning preceding statements.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName, HasArgList},
};
use std::collections::HashMap;
use whippy_candidate::Candidate;

#[derive(Default)]
pub struct Bindings {
    locals: HashMap<(TextRange, String), ra_ap_syntax::TextSize>,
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
            // Preorder traversal visits a let before its initializer. Keep the
            // earliest point at which this name is in scope for nested patterns.
            if let std::collections::hash_map::Entry::Vacant(entry) = self.locals.entry(key) {
                entry.insert(node.text_range().end());
                if !parameter_or_arm(node, name) {
                    return None;
                }
            }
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
        let (pattern, initializer, closure_binding) =
            if let Some(arm) = ast::MatchArm::cast(node.clone()) {
                let matching = node.ancestors().find_map(ast::MatchExpr::cast)?;
                (arm.pat()?, matching.expr()?, false)
            } else if let Some(condition) = ast::LetExpr::cast(node.clone()) {
                (condition.pat()?, condition.expr()?, false)
            } else if let Some(closure) = ast::ClosureExpr::cast(node.clone()) {
                let initializer = node.ancestors().skip(1).find_map(ast::LetStmt::cast)?;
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
        let mut fields = match pattern {
            ast::Pat::TupleStructPat(tuple)
                if !closure_binding && tuple.path()?.syntax().text() == "Some" =>
            {
                tuple.fields()
            },
            ast::Pat::SlicePat(slice) if closure_binding => slice.pats(),
            _ => return None,
        };
        let ast::Pat::IdentPat(binding) = fields.next()? else {
            return None;
        };
        if fields.next().is_some()
            || binding.pat().is_some()
            || binding.mut_token().is_some()
            || binding.ref_token().is_some()
        {
            return None;
        }
        let ident = binding.name()?;
        let scope = node
            .ancestors()
            .find_map(ast::StmtList::cast)?
            .syntax()
            .text_range();
        if *self.locals.get(&(scope, ident.text().to_owned()))? > node.text_range().start() {
            return None;
        }
        let class = match &initializer {
            ast::Expr::ClosureExpr(_) if closure_binding => Classification::Unrelated,
            ast::Expr::PathExpr(path) if path.syntax().text() == ident.text() => {
                Classification::Reuse
            },
            ast::Expr::CallExpr(call) if call.expr()?.syntax().text() == "Some" => {
                let mut args = call.arg_list()?.args();
                if !matches!(args.next()?, ast::Expr::Literal(_)) || args.next().is_some() {
                    return None;
                }
                Classification::Unrelated
            },
            _ => return None,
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
            format!(
                "`{pat}` is shadowed by itself in `{}`",
                init.syntax().text()
            ),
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
