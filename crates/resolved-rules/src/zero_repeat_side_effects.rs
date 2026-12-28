use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::zero_repeat_side_effects",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let array = ast::ArrayExpr::cast(node.clone())?;
        let ast::ArrayExprKind::Repeat { repeat: Some(count), initializer: Some(initializer) } = array.kind() else {
            return None;
        };
        if count.syntax().text().to_string() != "0" || !has_call(initializer.syntax()) {
            return None;
        }
        Some(Self { range: node.text_range() })
    }

    #[must_use]
    pub fn candidate(&self) -> Candidate {
        Candidate {
            lint: &LINT,
            range: self.range,
            message: "expression with side effects as the initial value in a zero-sized array initializer",
        }
    }
}

fn has_call(node: &SyntaxNode) -> bool {
    node.descendants().any(|child| {
        ast::CallExpr::can_cast(child.kind())
            || ast::MethodCallExpr::can_cast(child.kind())
            || ast::MacroExpr::can_cast(child.kind())
            || ast::TryExpr::can_cast(child.kind())
    })
}

#[cfg(test)]
#[path = "tests/zero_repeat_side_effects.rs"]
mod tests;
