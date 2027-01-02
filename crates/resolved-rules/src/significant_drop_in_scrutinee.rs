use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::significant_drop_in_scrutinee",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    insertion: TextRange,
    expression: String,
    replacement: &'static str,
    indent: String,
    kind: Kind,
}

#[derive(Clone, Copy)]
enum Kind {
    Match,
    IfLet,
    WhileLet,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            return Self::lower_assignment(&binary);
        }
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if let Some(site) = Self::lower_let_condition(&call) {
            return Some(site);
        }
        let operand = match call.syntax().parent().and_then(ast::PrefixExpr::cast) {
            Some(prefix)
                if prefix.op_kind() == Some(ast::UnaryOp::Deref)
                    && matches!(call.receiver()?, ast::Expr::AwaitExpr(_))
                    && call.name_ref()?.text() == "unwrap"
                    && ast::MatchExpr::can_cast(prefix.syntax().parent()?.kind()) =>
            {
                prefix.syntax().clone()
            },
            _ => call.syntax().clone(),
        };
        let mut current = operand.clone();
        loop {
            let parent = current.parent()?;
            if let Some(tuple) = ast::TupleExpr::cast(parent.clone()) {
                current = tuple.syntax().clone();
                continue;
            }
            if let Some(binary) = ast::BinExpr::cast(parent.clone()) {
                if !matches!(binary.op_kind()?, ast::BinaryOp::CmpOp(_)) {
                    return None;
                }
                current = binary.syntax().clone();
                continue;
            }
            let matched = ast::MatchExpr::cast(parent)?;
            let scrutinee = matched.expr()?;
            if !scrutinee
                .syntax()
                .text_range()
                .contains_range(current.text_range())
            {
                return None;
            }
            let (start, _) = line_prefix(matched.match_token()?);
            let (_, indent) = line_prefix(call.syntax().first_token()?);
            return Some(Self {
                range: operand.text_range(),
                insertion: TextRange::empty(start),
                expression: operand.text().to_string(),
                replacement: "value",
                indent: " ".repeat(indent),
                kind: Kind::Match,
            });
        }
    }

    fn lower_let_condition(call: &ast::MethodCallExpr) -> Option<Self> {
        let let_expr = ast::LetExpr::cast(call.syntax().parent()?)?;
        let parent = let_expr.syntax().parent()?;
        let (token, kind) = match call.name_ref()?.text().as_ref() {
            "copied" if matches!(call.receiver()?, ast::Expr::MethodCallExpr(first) if first.name_ref().is_some_and(|name| name.text()=="first")) => {
                (ast::IfExpr::cast(parent)?.if_token()?, Kind::IfLet)
            },
            "pop" => (ast::WhileExpr::cast(parent)?.while_token()?, Kind::WhileLet),
            _ => return None,
        };
        let (start, _) = line_prefix(token);
        let (_, indent) = line_prefix(call.syntax().first_token()?);
        Some(Self {
            range: call.syntax().text_range(),
            insertion: TextRange::empty(start),
            expression: call.syntax().text().to_string(),
            replacement: "value",
            indent: " ".repeat(indent),
            kind,
        })
    }

    fn lower_assignment(binary: &ast::BinExpr) -> Option<Self> {
        if !matches!(binary.op_kind()?, ast::BinaryOp::Assignment { .. }) {
            return None;
        }
        let matched = ast::MatchExpr::cast(binary.syntax().parent()?)?;
        let scrutinee = matched.expr()?;
        if !scrutinee
            .syntax()
            .text_range()
            .contains_range(binary.syntax().text_range())
        {
            return None;
        }
        let (start, indent) = line_prefix(matched.match_token()?);
        let left = binary.lhs()?;
        let right = binary.rhs()?;
        let (range, expression, replacement) = if guard_field(&left) {
            (
                binary.syntax().text_range(),
                binary.syntax().text().to_string(),
                "()",
            )
        } else if guard_field(&right) {
            (
                right.syntax().text_range(),
                right.syntax().text().to_string(),
                "value",
            )
        } else {
            return None;
        };
        Some(Self {
            range,
            insertion: TextRange::empty(start),
            expression,
            replacement,
            indent: " ".repeat(indent),
            kind: Kind::Match,
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        crate::ask(self.range, whippy_evidence::Want::GuardScalar)
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &whippy_evidence::Facts,
    ) -> Option<(Candidate, Vec<crate::SourceEdit>)> {
        let ask = self.ask();
        if !facts.holds(ask.span, ask.want) {
            return None;
        }
        let edits = if matches!(self.kind, Kind::WhileLet) {
            Vec::new()
        } else {
            vec![
                crate::SourceEdit {
                    range: self.insertion,
                    replacement: format!(
                        "{}{};\n{}",
                        if self.replacement == "()" {
                            ""
                        } else {
                            "let value = "
                        },
                        self.expression,
                        self.indent
                    ),
                },
                crate::SourceEdit {
                    range: self.range,
                    replacement: self.replacement.into(),
                },
            ]
        };
        let message = match self.kind {
            Kind::Match => {
                "temporary with significant `Drop` in `match` scrutinee will live until the end of the `match` expression"
            },
            Kind::IfLet => {
                "temporary with significant `Drop` in `if let` scrutinee will live until the end of the `if let` expression"
            },
            Kind::WhileLet => {
                "temporary with significant `Drop` in `while let` scrutinee will live until the end of the `while let` expression"
            },
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message,
            },
            edits,
        ))
    }
}

fn guard_field(expression: &ast::Expr) -> bool {
    let Some(field) = ast::FieldExpr::cast(expression.syntax().clone()) else {
        return false;
    };
    let Some(base) = field.expr() else {
        return false;
    };
    matches!(base, ast::Expr::MethodCallExpr(_))
}

// Clippy inserts the binding at the first code on the match line,
// but indents the next line from the extracted operand.
fn line_prefix(mut token: ra_ap_syntax::SyntaxToken) -> (ra_ap_syntax::TextSize, usize) {
    let mut start = token.text_range().start();
    while let Some(previous) = token.prev_token() {
        if let Some((_, suffix)) = previous.text().rsplit_once('\n') {
            return (
                start,
                suffix.chars().take_while(|c| c.is_whitespace()).count(),
            );
        }
        if previous.kind() != ra_ap_syntax::SyntaxKind::WHITESPACE {
            start = previous.text_range().start();
        }
        token = previous;
    }
    (start, 0)
}

#[cfg(test)]
#[path = "tests/significant_drop_in_scrutinee.rs"]
mod tests;
