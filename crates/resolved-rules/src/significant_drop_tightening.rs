//! Detect standard mutex guards held past their final direct scalar use.
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasName};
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
        let ast::Pat::IdentPat(pattern) = local.pat()? else {
            return None;
        };
        let name = pattern.name()?.text().to_string();
        let initializer = local.initializer()?;
        let ast::Expr::MethodCallExpr(unwrap) = &initializer else {
            return None;
        };
        if unwrap.name_ref()?.text() != "unwrap" {
            return None;
        }
        let ast::Expr::MethodCallExpr(lock) = unwrap.receiver()? else {
            return None;
        };
        if lock.name_ref()?.text() != "lock" {
            return None;
        }
        let statement_list = ast::StmtList::cast(local.syntax().parent()?)?;
        let later = statement_list
            .statements()
            .skip_while(|stmt| stmt.syntax() != node)
            .skip(1);
        let mut uses = Vec::new();
        let mut work = false;
        for stmt in later {
            let expr = match &stmt {
                ast::Stmt::LetStmt(binding) => binding.initializer()?,
                ast::Stmt::ExprStmt(statement) => statement.expr()?,
                _ => return None,
            };
            let count = mentions(stmt.syntax(), &name);
            if count > 0 {
                if work || count != 1 {
                    return None;
                }
                let receiver = match &expr {
                    ast::Expr::MethodCallExpr(call) => call.receiver()?,
                    ast::Expr::PrefixExpr(prefix) if prefix.op_kind()? == ast::UnaryOp::Deref => {
                        prefix.expr()?
                    },
                    _ => return None,
                };
                if !matches!(&receiver, ast::Expr::PathExpr(path) if path.syntax().text() == name.as_str())
                {
                    return None;
                }
                uses.push((stmt, receiver.syntax().text_range(), expr));
            } else if matches!(expr, ast::Expr::CallExpr(_)) && !uses.is_empty() {
                work = true;
            } else {
                return None;
            }
        }
        if let Some(tail) = statement_list.tail_expr() {
            if mentions(tail.syntax(), &name) != 0 {
                return None;
            }
            work |= matches!(tail, ast::Expr::CallExpr(_));
        }
        if !work {
            return None;
        }
        let (last, receiver, expression) = uses.last()?;
        let binding_range = pattern.name()?.syntax().text_range();
        let last_range = statement_range(last)?;
        let edits = if uses.len() == 1 {
            if !matches!(expression, ast::Expr::MethodCallExpr(_)) {
                return None;
            }
            let text = last.syntax().text().to_string();
            let base = last.syntax().text_range().start();
            let before = text.get(
                usize::from(last_range.start() - base)..usize::from(receiver.start() - base),
            )?;
            let after = text.get(usize::from(receiver.end() - base)..)?;
            let indent = indentation(local.let_token()?);
            vec![
                crate::SourceEdit {
                    range: TextRange::new(
                        local.let_token()?.text_range().start(),
                        node.text_range().end(),
                    ),
                    replacement: format!(
                        "\n{indent}{before}{}{after}",
                        initializer.syntax().text()
                    ),
                },
                crate::SourceEdit {
                    range: last_range,
                    replacement: String::new(),
                },
            ]
        } else {
            let indent = indentation(last.syntax().last_token()?);
            vec![crate::SourceEdit {
                range: TextRange::empty(last_range.end()),
                replacement: format!("\n{indent}drop({name});"),
            }]
        };
        Some(Self {
            range: binding_range,
            ask: crate::ask(pattern.syntax().text_range(), Want::TightenGuard),
            edits,
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, &[crate::SourceEdit])> {
        matches!(
            facts.answer(self.ask.span, self.ask.want)?,
            Answer::Holds(true)
        )
        .then(|| {
            (
                Candidate {
                    lint: &LINT,
                    range: self.range,
                    message: "temporary with significant `Drop` can be early dropped",
                },
                self.edits.as_slice(),
            )
        })
    }
}

fn mentions(node: &ra_ap_syntax::SyntaxNode, name: &str) -> usize {
    node.descendants_with_tokens()
        .filter_map(|part| part.into_token())
        .filter(|token| token.text() == name)
        .take(2)
        .count()
}

fn statement_range(stmt: &ast::Stmt) -> Option<TextRange> {
    let start = match stmt {
        ast::Stmt::LetStmt(binding) => binding.let_token()?.text_range().start(),
        ast::Stmt::ExprStmt(statement) => statement.expr()?.syntax().text_range().start(),
        _ => return None,
    };
    Some(TextRange::new(start, stmt.syntax().text_range().end()))
}

fn indentation(mut token: ra_ap_syntax::SyntaxToken) -> String {
    while let Some(previous) = token.prev_token() {
        if let Some((_, tail)) = previous.text().rsplit_once('\n') {
            return " ".repeat(tail.chars().take_while(|c| c.is_whitespace()).count());
        }
        token = previous;
    }
    String::new()
}

#[cfg(test)]
#[path = "tests/significant_drop_tightening.rs"]
mod tests;
