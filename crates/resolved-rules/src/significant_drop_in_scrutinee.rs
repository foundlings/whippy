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
    indent: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        let mut current = call.syntax().clone();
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
                range: call.syntax().text_range(),
                insertion: TextRange::empty(start),
                expression: call.syntax().text().to_string(),
                indent: " ".repeat(indent),
            });
        }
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
        let edits = vec![
            crate::SourceEdit {
                range: self.insertion,
                replacement: format!("let value = {};\n{}", self.expression, self.indent),
            },
            crate::SourceEdit {
                range: self.range,
                replacement: "value".into(),
            },
        ];
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "temporary with significant `Drop` in `match` scrutinee will live until the end of the `match` expression",
            },
            edits,
        ))
    }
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
