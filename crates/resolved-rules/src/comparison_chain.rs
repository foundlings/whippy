use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::comparison_chain",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

const MESSAGE: &str = "`if` chain can be rewritten with `match`";

pub struct Site {
    pub range: TextRange,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let branch = ast::IfExpr::cast(node.clone())?;
        if node
            .parent()
            .is_some_and(|p| ast::IfExpr::can_cast(p.kind()))
        {
            return None;
        }
        let mut count = 1;
        let mut current = branch;
        loop {
            match current.else_branch()? {
                ast::ElseBranch::IfExpr(next) => {
                    count += 1;
                    current = next;
                },
                ast::ElseBranch::Block(_) if count >= 2 => break,
                ast::ElseBranch::Block(_) => return None,
            }
        }
        let first = ast::IfExpr::cast(node.clone())?;
        let ast::Expr::BinExpr(comparison) = first.condition()? else {
            return None;
        };
        if !matches!(comparison.op_kind()?, ast::BinaryOp::CmpOp(_)) {
            return None;
        }
        let operand = |e: ast::Expr| {
            let text = e.syntax().text().to_string();
            if matches!(
                e,
                ast::Expr::BinExpr(_) | ast::Expr::CastExpr(_) | ast::Expr::PrefixExpr(_)
            ) {
                format!("({text})")
            } else {
                text
            }
        };
        let left = operand(comparison.lhs()?);
        let right = operand(comparison.rhs()?);
        Some(Self {
            range: node.text_range(),
            replacement: format!("match {left}.cmp(&{right}) {{...}}"),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::ComparisonChain)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, &str)> {
        if !matches!(
            facts.answer(self.question().span, Want::ComparisonChain),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: MESSAGE,
            },
            &self.replacement,
        ))
    }
}
