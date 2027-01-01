//! Detect standard mutex guards held past their final direct scalar use.
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::significant_drop_tightening",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    ask: Ask,
    edits: Vec<crate::SourceEdit>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let local = ast::LetStmt::cast(node.clone())?;
        let pattern = ast::IdentPat::cast(local.pat()?)?;
        let name = pattern.name()?.text().to_string();
        let initializer = local.initializer()?;
        let ast::Expr::MethodCallExpr(unwrap) = initializer else { return None };
        if unwrap.name_ref()?.text() != "unwrap" { return None; }
        let ast::Expr::MethodCallExpr(lock) = unwrap.receiver()? else { return None };
        if lock.name_ref()?.text() != "lock" { return None; }
        let statement_list = ast::StmtList::cast(local.syntax().parent()?)?;
        let statements = statement_list.statements().collect::<Vec<_>>();
        let position = statements.iter().position(|stmt| stmt.syntax() == local.syntax())?;
        let mut use_statements = Vec::new();
        for statement in statements.iter().skip(position + 1) {
            if statement.syntax().text().to_string().contains(&format!("drop({name})")) { return None; }
            let text = statement.syntax().text().to_string();
            if text.contains(&name) {
                if text.matches(&name).count() != 1 { return None; }
                use_statements.push(statement.clone());
            } else if !use_statements.is_empty() {
                break;
            }
        }
        let last = use_statements.last()?;
        let body_tail = statement_list.expr();
        if body_tail.is_some_and(|expr| expr.syntax().text().to_string().contains(&name)) { return None; }
        let binding_range = pattern.syntax().text_range();
        let end = last.syntax().text_range().end();
        let edits = if use_statements.len() == 1 {
            let use_stmt = last.syntax().text().to_string();
            let init = initializer.syntax().text().to_string();
            let receiver = format!("{name}.");
            if !use_stmt.contains(&receiver) { return None; }
            let shortened = use_stmt.replacen(&receiver, &format!("{init}."), 1);
            vec![
                crate::SourceEdit { range: local.syntax().text_range(), replacement: String::new() },
                crate::SourceEdit { range: last.syntax().text_range(), replacement: shortened },
            ]
        } else {
            let source = last.syntax().text().to_string();
            let indent = source.chars().take_while(|ch| *ch == ' ').count();
            vec![crate::SourceEdit { range: TextRange::empty(end), replacement: format!("\n{}drop({name});", " ".repeat(indent)) }]
        };
        Some(Self { range: binding_range, ask: crate::ask(binding_range, Want::TightenGuard), edits })
    }

    #[must_use]
    pub fn ask(&self) -> Ask { self.ask }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, Vec<crate::SourceEdit>)> {
        matches!(facts.answer(self.ask.span, self.ask.want)?, Answer::Holds(true)).then(|| (
            Candidate { lint: &LINT, range: self.range, message: "temporary with significant `Drop` can be early dropped" },
            self.edits.clone(),
        ))
    }
}

#[cfg(test)]
#[path = "tests/significant_drop_tightening.rs"]
mod tests;
