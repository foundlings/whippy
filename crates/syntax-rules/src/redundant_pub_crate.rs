use ra_ap_syntax::{SyntaxNode, TextRange};

pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(_node: &SyntaxNode) -> Vec<Self> {
        Vec::new()
    }
}

#[cfg(test)]
#[path = "tests/redundant_pub_crate.rs"]
mod tests;
