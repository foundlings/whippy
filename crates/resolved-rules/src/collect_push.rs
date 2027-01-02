//! A collected iterator followed by adjacent pushes and a final iterator use.
use crate::SourceEdit;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use ra_ap_syntax::ast::{HasArgList, HasName};
use crate::needless_collect::LINT;

enum Operation {
    Front(String),
    Back(String),
    Extend(String),
}

pub struct Site {
    pub range: TextRange,
    question: Ask,
    edits: Vec<SourceEdit>,
    seed: String,
    operations: Vec<Operation>,
    iteration: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        let ast::Pat::IdentPat(binding) = statement.pat()? else {
            return None;
        };
        if binding.mut_token().is_none() || binding.ref_token().is_some() || binding.pat().is_some()
        {
            return None;
        }
        let name = binding.name()?.text().to_string();
        let initializer = statement.initializer()?;
        let ast::Expr::MethodCallExpr(collect) = initializer else {
            return None;
        };
        if !collect
            .name_ref()
            .is_some_and(|name| name.text() == "collect")
        {
            return None;
        }
        let first_next = statement.syntax().next_sibling()?;
        let seed = collect.receiver()?.syntax().text().to_string();
        let mut edits = vec![SourceEdit {
            range: statement.syntax().text_range(),
            replacement: String::new(),
        }];
        let mut operations = Vec::new();
        let mut next = first_next;
        loop {
            let Some(expr_statement) = ast::ExprStmt::cast(next.clone()) else {
                break;
            };
            let Some(expression) = expr_statement.expr() else {
                break;
            };
            let ast::Expr::MethodCallExpr(call) = expression else {
                break;
            };
            if !receiver_name(&call, &name) {
                break;
            }
            let method = call.name_ref()?.text().to_string();
            if !matches!(
                method.as_str(),
                "push" | "push_back" | "push_front" | "extend"
            ) {
                break;
            }
            let args = call.arg_list()?;
            if args.args().count() != 1 {
                return None;
            }
            let arg = args.args().next()?;
            let value = arg.syntax().text().to_string();
            operations.push(match (method.as_str(), arg) {
                ("extend", ast::Expr::PathExpr(_)) => Operation::Extend(value),
                ("push_front", ast::Expr::Literal(_)) => Operation::Front(value),
                ("push" | "push_back", ast::Expr::Literal(_)) => Operation::Back(value),
                _ => return None,
            });
            edits.push(SourceEdit {
                range: expr_statement.syntax().text_range(),
                replacement: String::new(),
            });
            next = next.next_sibling()?;
        }
        if operations.is_empty() {
            return None;
        }
        let final_expression = if let Some(statement) = ast::ExprStmt::cast(next.clone()) {
            statement.expr()?
        } else {
            ast::Expr::cast(next.clone())?
        };
        let mut cursor = final_expression;
        let into_iter = loop {
            let ast::Expr::MethodCallExpr(call) = cursor else {
                return None;
            };
            if call
                .name_ref()
                .is_some_and(|name| name.text() == "into_iter")
            {
                if !receiver_name(&call, &name) {
                    return None;
                }
                break call;
            }
            cursor = call.receiver()?;
        };
        Some(Self {
            range: collect.name_ref()?.syntax().text_range(),
            question: crate::ask(statement.syntax().text_range(), Want::CollectPush),
            edits,
            seed,
            operations,
            iteration: into_iter.syntax().text_range(),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, clippy: bool) -> Option<(Candidate, Vec<SourceEdit>)> {
        if !matches!(
            facts.answer(self.question.span, self.question.want),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        let mut replacement = self.seed.clone();
        let mut remaining = self.operations.as_slice();
        while let Some(operation) = remaining.first() {
            match operation {
                Operation::Extend(value) => {
                    replacement.push_str(&format!(".chain({value})"));
                    remaining = remaining.get(1..)?;
                },
                Operation::Front(_) | Operation::Back(_) => {
                    let mut front = Vec::new();
                    let mut back = Vec::new();
                    while let Some((op, tail)) = remaining.split_first() {
                        match op {
                            Operation::Front(x) => front.push(x.as_str()),
                            Operation::Back(x) => back.push(x.as_str()),
                            Operation::Extend(_) => break,
                        }
                        remaining = tail;
                    }
                    if !clippy {
                        front.reverse();
                    }
                    if !front.is_empty() {
                        replacement =
                            format!("[{}].into_iter().chain({replacement})", front.join(", "));
                    }
                    if !back.is_empty() {
                        replacement.push_str(&format!(".chain([{}])", back.join(", ")));
                    }
                },
            }
        }
        let mut edits = self.edits.clone();
        edits.push(SourceEdit {
            range: self.iteration,
            replacement,
        });
        Some((
            Candidate {
                range: self.range,
                lint: &LINT,
                message: "avoid using `collect()` when not needed",
            },
            edits,
        ))
    }
}

fn receiver_name(call: &ast::MethodCallExpr, name: &str) -> bool {
    matches!(call.receiver(), Some(ast::Expr::PathExpr(path)) if path.path().and_then(|path| path.as_single_name_ref()).is_some_and(|found| found.text() == name))
}

#[cfg(test)]
#[path = "tests/collect_push.rs"]
mod tests;
