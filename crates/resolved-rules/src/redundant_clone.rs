use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{BinaryOp, HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_clone",
    groups: &["clippy::nursery"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    suffix: TextRange,
}

#[cfg(test)]
#[path = "tests/redundant_clone.rs"]
mod tests;

fn binding(stmt: &ast::LetStmt) -> Option<String> {
    let ast::Pat::IdentPat(pat) = stmt.pat()? else {
        return None;
    };
    if pat.ref_token().is_some() || pat.mut_token().is_some() || pat.pat().is_some() {
        return None;
    }
    Some(pat.name()?.text().to_string())
}

fn last_use(stmt: &ast::LetStmt, path: &ast::PathExpr) -> Option<()> {
    let previous = ast::LetStmt::cast(stmt.syntax().prev_sibling()?)?;
    let name = binding(&previous)?;
    if !path.syntax().text().eq(name.as_str()) {
        return None;
    }
    // Include macro token trees and implicit format captures. A fresh binding
    // shadows the old one only after its initializer has been evaluated.
    let mut next = stmt.syntax().next_sibling();
    while let Some(node) = next {
        let shadow =
            ast::LetStmt::cast(node.clone()).filter(|s| binding(s).as_ref() == Some(&name));
        let inspected = match &shadow {
            Some(s) => s.initializer()?.syntax().clone(),
            None => node.clone(),
        };
        if inspected
            .descendants_with_tokens()
            .filter_map(|e| e.into_token())
            .any(|t| {
                t.text().trim_start_matches("r#") == name.trim_start_matches("r#")
                    || (t.text().contains('{') && t.text().contains(&name))
            })
        {
            return None;
        }
        if shadow.is_some() {
            break;
        }
        next = node.next_sibling();
    }
    Some(())
}

fn direct_path(expression: ast::Expr) -> Option<ast::PathExpr> {
    match expression {
        ast::Expr::PathExpr(path) => Some(path),
        _ => None,
    }
}

fn preceding_binding(statement: &SyntaxNode, source: &ast::PathExpr) -> Option<String> {
    let previous = ast::LetStmt::cast(statement.prev_sibling()?)?;
    let name = binding(&previous)?;
    if !source.syntax().text().eq(name.as_str()) {
        return None;
    }
    Some(name)
}

fn no_later_use(statement: &SyntaxNode, name: &str) -> Option<()> {
    let mut next = statement.next_sibling();
    while let Some(node) = next {
        let shadow = ast::LetStmt::cast(node.clone()).filter(|stmt| {
            binding(stmt).as_deref() == Some(name)
        });
        let inspected = match &shadow {
            Some(stmt) => stmt.initializer()?.syntax().clone(),
            None => node.clone(),
        };
        if inspected
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .any(|token| {
                token.text().trim_start_matches("r#") == name.trim_start_matches("r#")
                    || (token.text().contains('{') && token.text().contains(name))
            })
        {
            return None;
        }
        if shadow.is_some() {
            break;
        }
        next = node.next_sibling();
    }
    Some(())
}

fn expression_statement(node: &SyntaxNode, source: &ast::PathExpr) -> Option<SyntaxNode> {
    let parent = node.parent()?;
    if let Some(assignment) = ast::BinExpr::cast(parent.clone()) {
        if !matches!(assignment.op_kind(), Some(BinaryOp::Assignment { op: None }))
            || assignment.rhs()?.syntax() != node
            || direct_path(assignment.lhs()?)?.syntax().text() == source.syntax().text()
        {
            return None;
        }
        let statement = assignment.syntax().parent()?;
        ast::ExprStmt::cast(statement.clone())?;
        return Some(statement);
    }
    let arguments = ast::ArgList::cast(parent)?;
    if arguments.args().count() != 1 || arguments.args().next()?.syntax() != node {
        return None;
    }
    let push = ast::MethodCallExpr::cast(arguments.syntax().parent()?)?;
    if push.name_ref()?.text() != "push"
        || direct_path(push.receiver()?)?.syntax().text() == source.syntax().text()
    {
        return None;
    }
    let statement = push.syntax().parent()?;
    ast::ExprStmt::cast(statement.clone())?;
    Some(statement)
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if !matches!(
            call.name_ref()?.text(),
            "clone" | "to_string" | "to_owned" | "to_path_buf" | "to_os_string"
        ) || call.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let receiver = call.receiver()?;
        let source = direct_path(receiver.clone());
        if let Some(stmt) = ast::LetStmt::cast(node.parent()?).filter(|stmt| {
            stmt.initializer()
                .is_some_and(|initializer| initializer.syntax() == node)
        }) {
            if let Some(source) = source {
                last_use(&stmt, &source)?;
            } else if !matches!(receiver, ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)) {
                return None;
            }
        } else {
            let source = source?;
            let statement = expression_statement(node, &source)?;
            let name = preceding_binding(&statement, &source)?;
            no_later_use(&statement, &name)?;
        }
        Some(Self {
            range: node.text_range(),
            suffix: TextRange::new(
                call.dot_token()?.text_range().start(),
                node.text_range().end(),
            ),
        })
    }
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::RedundantOwnedClone)
    }
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        facts
            .holds(self.ask().span, Want::RedundantOwnedClone)
            .then(|| {
                (
                    Candidate {
                        lint: &LINT,
                        range: self.suffix,
                        message: "redundant clone",
                    },
                    crate::SourceEdit {
                        range: self.suffix,
                        replacement: String::new(),
                    },
                )
            })
    }
}
