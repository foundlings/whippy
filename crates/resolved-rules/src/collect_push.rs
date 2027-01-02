//! A collected iterator followed by adjacent pushes and a final iterator use.
use crate::SourceEdit;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_collect",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone)]
pub struct Site {
    pub range: TextRange,
    question: Ask,
    edits: Vec<SourceEdit>,
    seed: String,
    operations: Vec<(String, String)>,
    iteration: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        let ast::Pat::IdentPat(binding) = statement.pat()? else {
            return None;
        };
        if binding.mut_token().is_none() || binding.ref_token().is_some() || binding.pat().is_some() {
            return None;
        }
        let name = binding.name()?.text().to_string();
        let initializer = statement.initializer()?;
        let ast::Expr::MethodCallExpr(collect) = initializer else {
            return None;
        };
        if !collect.name_ref().is_some_and(|name| name.text() == "collect") {
            return None;
        }
        let first_next = statement.syntax().next_sibling()?;
        let seed = collect.receiver()?.syntax().text().to_string();
        let mut edits = vec![SourceEdit { range: statement.syntax().text_range(), replacement: String::new() }];
        let mut operations = Vec::new();
        let mut next = first_next;
        loop {
            let Some(expr_statement) = ast::ExprStmt::cast(next.clone()) else { break };
            let Some(expression) = expr_statement.expr() else { break };
            let ast::Expr::MethodCallExpr(call) = expression else { break };
            if !receiver_name(&call, &name) { break; }
            let method = call.name_ref()?.text().to_string();
            if !matches!(method.as_str(), "push" | "push_back" | "push_front" | "extend") { break; }
            let args = call.arg_list()?;
            if args.args().count() != 1 { return None; }
            let value = args.args().next()?.syntax().text().to_string();
            operations.push((method, value));
            edits.push(SourceEdit { range: expr_statement.syntax().text_range(), replacement: String::new() });
            next = next.next_sibling()?;
        }
        if operations.is_empty() { return None; }
        let final_expression = if let Some(statement) = ast::ExprStmt::cast(next.clone()) {
            statement.expr()?
        } else {
            ast::Expr::cast(next.clone())?
        };
        let mut cursor = final_expression;
        let into_iter = loop {
            let ast::Expr::MethodCallExpr(call) = cursor else { return None; };
            if call.name_ref().is_some_and(|name| name.text() == "into_iter") {
                if !receiver_name(&call, &name) { return None; }
                break call;
            }
            cursor = call.receiver()?;
        };
        Some(Self {
            range: statement.syntax().text_range(),
            question: crate::ask(statement.syntax().text_range(), Want::CollectPush),
            edits,
            seed,
            operations,
            iteration: into_iter.syntax().text_range(),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask { self.question }

    #[must_use]
    pub fn check(&self, facts: &Facts, clippy: bool) -> Option<(Candidate, Vec<SourceEdit>)> {
        if !matches!(facts.answer(self.question.span, self.question.want), Some(Answer::Holds(true))) { return None; }
        let mut prefix: Vec<&str> = Vec::new();
        let mut suffix = Vec::new();
        for (method, value) in &self.operations {
            match method.as_str() {
                "push_front" => prefix.push(value.as_str()),
                "push" | "push_back" => suffix.push(format!("[{value}]")),
                "extend" => suffix.push(value.clone()),
                _ => return None,
            }
        }
        if !clippy { prefix.reverse(); }
        let mut replacement = self.seed.clone();
        if !prefix.is_empty() {
            replacement = format!("[{}].into_iter().chain({replacement})", prefix.join(", "));
        }
        for part in suffix { replacement = format!("{replacement}.chain({part})"); }
        let mut edits = self.edits.clone();
        edits.push(SourceEdit { range: self.iteration, replacement });
        Some((Candidate { range: self.range, lint: &LINT, message: "avoid using `collect()` when not needed" }, edits))
    }
}

fn receiver_name(call: &ast::MethodCallExpr, name: &str) -> bool {
    matches!(call.receiver(), Some(ast::Expr::PathExpr(path)) if path.path().and_then(|path| path.as_single_name_ref()).is_some_and(|found| found.text() == name))
}

#[cfg(test)]
#[path = "tests/collect_push.rs"]
mod tests;
