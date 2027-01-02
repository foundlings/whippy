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

fn last_use(stmt: &SyntaxNode, path: &ast::PathExpr) -> Option<()> {
    let previous = ast::LetStmt::cast(stmt.prev_sibling()?)?;
    let name = binding(&previous)?;
    if !path.syntax().text().eq(name.as_str()) {
        return None;
    }
    // Include macro token trees and implicit format captures. A fresh binding
    // shadows the old one only after its initializer has been evaluated.
    let mut next = stmt.next_sibling();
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

fn distinct_destination(expr: ast::Expr, source: &ast::PathExpr) -> Option<()> {
    let ast::Expr::PathExpr(destination) = expr else {
        return None;
    };
    let target = destination.path()?.as_single_name_ref()?;
    let value = source.path()?.as_single_name_ref()?;
    (target.text().trim_start_matches("r#") != value.text().trim_start_matches("r#")).then_some(())
}

fn expression_statement(node: &SyntaxNode, source: &ast::PathExpr) -> Option<SyntaxNode> {
    let parent = node.parent()?;
    if let Some(assignment) = ast::BinExpr::cast(parent.clone()) {
        if !matches!(
            assignment.op_kind(),
            Some(BinaryOp::Assignment { op: None })
        ) || assignment.rhs()?.syntax() != node
        {
            return None;
        }
        distinct_destination(assignment.lhs()?, source)?;
        let statement = assignment.syntax().parent()?;
        ast::ExprStmt::cast(statement.clone())?;
        return Some(statement);
    }
    let arguments = ast::ArgList::cast(parent)?;
    if arguments.args().count() != 1 || arguments.args().next()?.syntax() != node {
        return None;
    }
    let push = ast::MethodCallExpr::cast(arguments.syntax().parent()?)?;
    if push.name_ref()?.text() != "push" {
        return None;
    }
    distinct_destination(push.receiver()?, source)?;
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
        let parent = node.parent()?;
        if let Some(stmt) = ast::LetStmt::cast(parent) {
            if stmt.initializer()?.syntax() != node {
                return None;
            }
            match call.receiver()? {
                ast::Expr::PathExpr(path) => last_use(stmt.syntax(), &path)?,
                ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_) => (),
                _ => return None,
            }
        } else {
            if call.name_ref()?.text() != "clone" {
                return None;
            }
            let ast::Expr::PathExpr(source) = call.receiver()? else {
                return None;
            };
            last_use(&expression_statement(node, &source)?, &source)?;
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
