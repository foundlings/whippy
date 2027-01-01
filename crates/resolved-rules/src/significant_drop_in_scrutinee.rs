use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::significant_drop_in_scrutinee",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    range: TextRange,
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
                current = binary.syntax().clone();
                continue;
            }
            let matched = ast::MatchExpr::cast(parent)?;
            let scrutinee = matched.expr()?;
            if !scrutinee.syntax().text_range().contains_range(current.text_range()) {
                return None;
            }
            let start = matched.syntax().text_range().start();
            let source = matched.syntax().text().to_string();
            let match_offset = source.find("match")?;
            let line_start = source[..match_offset].rfind('\n').map_or(0, |offset| offset + 1);
            let prefix = &source[line_start..match_offset];
            let indent = prefix.chars().take_while(|character| character.is_whitespace()).collect();
            return Some(Self {
                range: call.syntax().text_range(),
                insertion: TextRange::empty(start),
                expression: call.syntax().text().to_string(),
                indent,
            });
        }
    }

    #[must_use]
    pub fn ask(&self) -> crate::Ask {
        crate::ask(self.range, whippy_evidence::Want::SignificantDropInScrutinee)
    }

    #[must_use]
    pub fn check(&self, facts: &crate::Facts) -> Option<(Candidate, Vec<crate::SourceEdit>)> {
        let ask = self.ask();
        if !facts.holds(ask.span, ask.want) {
            return None;
        }
        let edits = vec![
            crate::SourceEdit {
                range: self.insertion,
                replacement: format!("let value = {};\n{}", self.expression, self.indent),
            },
            crate::SourceEdit { range: self.range, replacement: "value".into() },
        ];
        Some((Candidate {
            lint: &LINT,
            range: self.range,
            message: "temporary with significant `Drop` in `match` scrutinee will live until the end of the `match` expression",
        }, edits))
    }
}

#[cfg(test)]
#[path = "tests/significant_drop_in_scrutinee.rs"]
mod tests;
