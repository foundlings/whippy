use ra_ap_syntax::{AstNode, Direction, Edition, TextRange, ast, ast::BinaryOp};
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
    operands: [TextRange; 2],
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
                operands: [
                    binary.lhs()?.syntax().text_range(),
                    binary.rhs()?.syntax().text_range(),
                ],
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
            || (path_text == name.text() && macro_shadowed(node, name.text()))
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
        let mut args = parsed_call.arg_list()?.args();
        let first = args.next()?;
        let second = args.next()?;
        if first.syntax().text().to_string().trim() == "()"
            || second.syntax().text().to_string().trim() == "()"
        {
            return None;
        }
        let offset = tree.syntax().text_range().start().checked_sub(1.into())?;
        let first = first.syntax().text_range().checked_add(offset)?;
        let second = second.syntax().text_range().checked_add(offset)?;
        Some(Self {
            range: node.text_range(),
            operands: [first, second],
        })
    }
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.operands.iter().map(|range| Ask {
            span: Span {
                start: range.start().into(),
                end: range.end().into(),
            },
            want: Want::Unit,
        })
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.operands
            .iter()
            .any(|range| {
                facts.answer(
                    Span {
                        start: range.start().into(),
                        end: range.end().into(),
                    },
                    Want::Unit,
                ) == Some(&Answer::Holds(true))
            })
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "comparison of unit values is constant",
            })
    }
}

fn macro_shadowed(node: &ra_ap_syntax::SyntaxNode, name: &str) -> bool {
    let mut current = node.clone();
    while let Some(parent) = current.parent() {
        if current
            .siblings_with_tokens(Direction::Prev)
            .skip(1)
            .filter_map(ra_ap_syntax::NodeOrToken::into_node)
            .filter_map(ast::MacroRules::cast)
            .any(|definition| {
                definition.name().is_some_and(|defined| defined.text() == name)
            })
        {
            return true;
        }
        current = parent;
    }
    false
}

#[cfg(test)]
#[path = "tests/unit_cmp.rs"]
mod tests;
