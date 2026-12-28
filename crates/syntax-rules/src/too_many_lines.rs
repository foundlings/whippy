use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::too_many_lines",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Function {
    range: TextRange,
    lines: u64,
}

impl Function {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let body = function.body()?.stmt_list()?;
        let braces = [body.l_curly_token()?, body.r_curly_token()?];
        let mut lines = 0u64;
        let mut occupied = false;
        for token in body
            .syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        {
            if braces.contains(&token) {
                continue;
            }
            for part in token.text().split_inclusive('\n') {
                occupied |= !token.kind().is_trivia() && !part.trim().is_empty();
                if part.ends_with('\n') {
                    lines = lines.saturating_add(u64::from(occupied));
                    occupied = false;
                }
            }
        }
        Some(Self {
            range: crate::item_span(node)?,
            lines: lines.saturating_add(u64::from(occupied)),
        })
    }

    #[must_use]
    pub fn check(&self, threshold: u64) -> Option<Candidate> {
        (self.lines > threshold).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this function has too many lines",
        })
    }
}

#[cfg(test)]
#[path = "tests/too_many_lines.rs"]
mod tests;
