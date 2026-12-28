use crate::{ask, code_range, container_type};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::map_entry",
    groups: &["clippy::perf", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(branch: &ast::IfExpr) -> Option<Self> {
        if branch.else_branch().is_some() {
            return None;
        }
        let ast::Expr::PrefixExpr(negation) = branch.condition()? else {
            return None;
        };
        if negation
            .op_token()
            .is_none_or(|token| token.text() != "!")
        {
            return None;
        }
        let ast::Expr::MethodCallExpr(contains) = negation.expr()? else {
            return None;
        };
        if contains.name_ref()?.text() != "contains_key" {
            return None;
        }
        let receiver = contains.receiver()?;
        let lookup_key = contains.arg_list()?.args().next()?;
        let block = branch.then_branch()?;
        let statements = block.stmt_list()?.statements().collect::<Vec<_>>();
        let [statement] = statements.as_slice() else {
            return None;
        };
        let ast::Stmt::ExprStmt(statement) = statement else {
            return None;
        };
        let ast::Expr::MethodCallExpr(insert) = statement.expr()? else {
            return None;
        };
        if insert.name_ref()?.text() != "insert"
            || insert.receiver()?.syntax().text() != receiver.syntax().text()
        {
            return None;
        }
        let mut arguments = insert.arg_list()?.args();
        let inserted_key = arguments.next()?;
        if arguments.next().is_none()
            || arguments.next().is_some()
            || key_text(&lookup_key) != key_text(&inserted_key)
        {
            return None;
        }
        Some(Self {
            range: code_range(branch.syntax()),
            receiver: receiver.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.receiver, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        container_type::is_map(facts.answer(self.ask().span, Want::Type)).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "usage of `contains_key` followed by `insert` on a `HashMap`",
        })
    }
}

fn key_text(expression: &ast::Expr) -> String {
    let text = expression.syntax().text().to_string();
    let trimmed = text.trim();
    trimmed
        .strip_prefix('&')
        .unwrap_or(trimmed)
        .trim()
        .to_owned()
}

#[cfg(test)]
#[path = "tests/map_entry.rs"]
mod tests;
