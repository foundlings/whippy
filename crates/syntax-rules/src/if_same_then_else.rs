//! Adjacent arms in a written if chain with identical blocks.
use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::if_same_then_else",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub(crate) fn same_tokens(
    left: &ra_ap_syntax::SyntaxNode,
    right: &ra_ap_syntax::SyntaxNode,
) -> bool {
    fn tokens(node: &ra_ap_syntax::SyntaxNode) -> impl Iterator<Item = ra_ap_syntax::SyntaxToken> {
        node.descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|token| !token.kind().is_trivia())
    }
    let mut other = tokens(right);
    tokens(left).all(|token| {
        other
            .next()
            .is_some_and(|next| token.kind() == next.kind() && token.text() == next.text())
    }) && other.next().is_none()
}

// As in Clippy's block comparison, comments between statements count.
// Comments within statements and after a tail expression do not.
fn gap_comments(list: &ast::StmtList) -> impl Iterator<Item = (usize, String)> {
    let end = list.tail_expr().map_or_else(
        || list.syntax().text_range().end(),
        |tail| tail.syntax().text_range().start(),
    );
    let mut position = 0_usize;
    list.syntax()
        .children_with_tokens()
        .take_while(move |part| part.text_range().start() < end)
        .flat_map(move |part| {
            let at = position;
            if ast::Stmt::can_cast(part.kind()) {
                position = position.saturating_add(1);
            }
            // rust-analyzer attaches leading comments to the item they precede.
            let attached = part
                .as_node()
                .filter(|node| ast::Item::can_cast(node.kind()))
                .map(ra_ap_syntax::SyntaxNode::children_with_tokens)
                .into_iter()
                .flatten()
                .take_while(|entry| entry.kind().is_trivia())
                .filter_map(ra_ap_syntax::NodeOrToken::into_token);
            part.into_token()
                .into_iter()
                .chain(attached)
                .filter(|token| token.kind() == ra_ap_syntax::SyntaxKind::COMMENT)
                .map(move |token| (at, token.text().to_owned()))
        })
}

fn without_let(branch: &ast::IfExpr) -> bool {
    branch.condition().is_some_and(|condition| {
        !condition
            .syntax()
            .descendants()
            .any(|node| ast::LetExpr::can_cast(node.kind()))
    })
}

fn excluded_macro(block: &ast::BlockExpr) -> bool {
    block
        .syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .filter_map(|call| call.path())
        .filter_map(|path| path.segment())
        .filter_map(|segment| segment.name_ref())
        .any(|name| matches!(name.text(), "line" | "column" | "todo" | "unimplemented"))
}

#[must_use]
pub fn check(branch: &ast::IfExpr) -> Option<Candidate> {
    use ast::ElseBranch;
    if !without_let(branch) {
        return None;
    }
    let left = branch.then_branch()?;
    let right = match branch.else_branch()? {
        ElseBranch::Block(block) => block,
        ElseBranch::IfExpr(next) => {
            if !without_let(&next) {
                return None;
            }
            next.then_branch()?
        },
    };
    if !same_tokens(left.syntax(), right.syntax()) || excluded_macro(&left) {
        return None;
    }
    gap_comments(&left.stmt_list()?)
        .eq(gap_comments(&right.stmt_list()?))
        .then_some(Candidate {
            lint: &LINT,
            range: left.syntax().text_range(),
            message: "this `if` has identical blocks",
        })
}

use whippy_evidence::{Ask, Facts, Span, Want};

pub struct Site {
    pub range: ra_ap_syntax::TextRange,
    pub ask: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(branch: &ast::IfExpr) -> Option<Self> {
        let left = branch.then_branch()?;
        let ast::ElseBranch::Block(right) = branch.else_branch()? else {
            return None;
        };
        let (a, b) = (left.stmt_list()?, right.stmt_list()?);
        if a.statements().next().is_some() || b.statements().next().is_some() {
            return None;
        }
        match (a.tail_expr()?, b.tail_expr()?) {
            (ast::Expr::BinExpr(x), ast::Expr::BinExpr(y))
                if same_tokens(x.lhs()?.syntax(), y.rhs()?.syntax())
                    && same_tokens(x.rhs()?.syntax(), y.lhs()?.syntax()) => {},
            (ast::Expr::ForExpr(_), ast::Expr::ForExpr(_)) => {},
            _ => return None,
        }
        if !without_let(branch) || !gap_comments(&a).eq(gap_comments(&b)) {
            return None;
        }
        let range = branch.syntax().text_range();
        Some(Self {
            range: left.syntax().text_range(),
            ask: Ask {
                span: Span {
                    start: range.start().into(),
                    end: range.end().into(),
                },
                want: Want::EquivalentIfBranches,
            },
        })
    }

    #[must_use]
    pub fn resolve(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.ask.span, self.ask.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "this `if` has identical blocks",
            })
    }
}

#[cfg(test)]
#[path = "tests/if_same_then_else.rs"]
mod tests;
