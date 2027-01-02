use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::let_unit_value",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};
pub struct Site {
    pub range: TextRange,
    value: TextRange,
    removable_prefix: Option<TextRange>,
}
impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        if let Some(local) = ast::LetStmt::cast(node.clone()) {
            let value = local.initializer()?;
            if matches!(value, ast::Expr::AwaitExpr(_))
                || value.syntax().text() == "()"
                || local.ty().is_some_and(|ty| ty.syntax().text() == "()")
                || local.pat()?.syntax().text() == "()"
            {
                return None;
            }
            return Some(Self {
                range: node.text_range(),
                value: value.syntax().text_range(),
                removable_prefix: None,
            });
        }
        let assignment = ast::BinExpr::cast(node.clone())?;
        if assignment.op_kind()? != (ast::BinaryOp::Assignment { op: None })
            || assignment.lhs()?.syntax().text() != "_"
        {
            return None;
        }
        let value = assignment.rhs()?;
        if !matches!(
            value,
            ast::Expr::CallExpr(_) | ast::Expr::IfExpr(_) | ast::Expr::BlockExpr(_)
        ) {
            return None;
        }
        let value_range = value.syntax().text_range();
        let prefix = TextRange::new(node.text_range().start(), value_range.start());
        let commented = node
            .children_with_tokens()
            .filter_map(|element| element.into_token())
            .any(|token| {
                token.kind() == ra_ap_syntax::SyntaxKind::COMMENT
                    && prefix.contains_range(token.text_range())
            });
        Some(Self {
            range: node.text_range(),
            value: value_range,
            removable_prefix: (!commented).then_some(prefix),
        })
    }
    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.value.start().into(),
                end: self.value.end().into(),
            },
            want: Want::Unit,
        }
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask().span, Want::Unit) == Some(&Answer::Holds(true))).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "this let-binding has unit value",
            },
        )
    }

    #[must_use]
    pub fn edit(&self) -> Option<crate::SourceEdit> {
        Some(crate::SourceEdit {
            range: self.removable_prefix?,
            replacement: String::new(),
        })
    }
}
#[cfg(test)]
#[path = "tests/let_unit_value.rs"]
mod tests;
