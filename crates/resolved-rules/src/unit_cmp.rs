use ra_ap_syntax::{AstNode, Edition, TextRange, ast, ast::BinaryOp};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unit_cmp",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub struct Site {
    pub range: TextRange,
    operand: TextRange,
}
impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            if !matches!(binary.op_kind()?, BinaryOp::CmpOp(_)) {
                return None;
            }
            return Some(Self {
                range: node.text_range(),
                operand: binary.lhs()?.syntax().text_range(),
            });
        }

        let call = ast::MacroCall::cast(node.clone())?;
        let path = call.path()?;
        let name = path.segment()?.name_ref()?;
        let path_text = path.syntax().text().to_string();
        if !matches!(
            name.text(),
            "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne"
        ) || (path_text != name.text()
            && path_text != format!("std::{}", name.text())
            && path_text != format!("core::{}", name.text()))
        {
            return None;
        }
        let tree = call.token_tree()?;
        let text = tree.to_string();
        let inner = text.get(1..text.len().checked_sub(1)?)?;
        let parsed = ast::Expr::parse(&format!("f({inner})"), Edition::Edition2024);
        if !parsed.errors().is_empty() {
            return None;
        }
        let ast::Expr::CallExpr(parsed_call) = parsed.tree() else {
            return None;
        };
        let arguments = parsed_call.arg_list()?;
        let mut args = arguments.args();
        let first = args.next()?;
        let second = args.next()?;
        if first.syntax().text().to_string().trim() == "()"
            || second.syntax().text().to_string().trim() == "()"
        {
            return None;
        }
        let offset = tree.syntax().text_range().start().checked_sub(1.into())?;
        let first = first.syntax().text_range().checked_add(offset)?;
        Some(Self {
            range: node.text_range(),
            operand: first,
        })
    }
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        std::iter::once(Ask {
            span: Span {
                start: self.operand.start().into(),
                end: self.operand.end().into(),
            },
            want: Want::Unit,
        })
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(
            Span {
                start: self.operand.start().into(),
                end: self.operand.end().into(),
            },
            Want::Unit,
        ) == Some(&Answer::Holds(true)))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "comparison of unit values is constant",
            })
    }
}

#[cfg(test)]
#[path = "tests/unit_cmp.rs"]
mod tests;
