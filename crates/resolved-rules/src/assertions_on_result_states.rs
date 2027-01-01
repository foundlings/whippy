//! Assertions that inspect only the variant of a standard `Result`.
use ra_ap_syntax::{AstNode, Edition, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::assertions_on_result_states",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
    operand: String,
    method: &'static str,
    message: &'static str,
    statement: bool,
    block_tail: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MacroCall::cast(node.clone())?;
        let name = call.path()?.segment()?.name_ref()?;
        if name.text() != "assert" {
            return None;
        }
        let tree = call.token_tree()?;
        let text = tree.syntax().text().to_string();
        let inner = text.get(1..text.len().checked_sub(1)?)?;
        let parsed = ast::Expr::parse(inner, Edition::Edition2024);
        if !parsed.errors().is_empty() {
            return None;
        }
        let ast::Expr::MethodCallExpr(condition) = parsed.tree() else {
            return None;
        };
        if condition.arg_list()?.args().next().is_some() {
            return None;
        }
        let (method, message) = match condition.name_ref()?.text() {
            "is_ok" => ("unwrap", "called `assert!` with `Result::is_ok`"),
            "is_err" => ("unwrap_err", "called `assert!` with `Result::is_err`"),
            _ => return None,
        };
        let receiver = ungroup(condition.receiver()?)?;
        if !matches!(
            receiver,
            ast::Expr::PathExpr(_) | ast::Expr::CallExpr(_) | ast::Expr::MacroExpr(_)
        ) {
            return None;
        }
        let operand = receiver.syntax().text().to_string();
        let statement = node
            .ancestors()
            .skip(1)
            .take(2)
            .any(|ancestor| ast::Stmt::can_cast(ancestor.kind()));
        let block_tail = node.ancestors().skip(1).find_map(ast::BlockExpr::cast)
            .and_then(|block| block.tail_expr())
            .is_some_and(|tail| tail.syntax().text_range().contains_range(node.text_range()));
        Some(Self {
            range: node.text_range(),
            call: node.text_range(),
            operand,
            method,
            message,
            statement,
            block_tail,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.call, Want::ResultAssertion)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let Answer::Holds(true) = facts.answer(self.question().span, Want::ResultAssertion)? else {
            return None;
        };
        let replacement = if self.statement {
            format!("{}.{}()", self.operand, self.method)
        } else if self.block_tail {
            format!("{}.{}();", self.operand, self.method)
        } else {
            format!("{{ {}.{}(); }}", self.operand, self.method)
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: self.message,
            },
            crate::SourceEdit {
                range: self.range,
                replacement,
            },
        ))
    }
}

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    loop {
        match expression {
            ast::Expr::ParenExpr(group) => expression = group.expr()?,
            other => return Some(other),
        }
    }
}
