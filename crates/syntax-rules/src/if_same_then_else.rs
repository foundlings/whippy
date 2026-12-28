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
    (same_tokens(left.syntax(), right.syntax()) && !excluded_macro(&left)).then_some(Candidate {
        lint: &LINT,
        range: left.syntax().text_range(),
        message: "this `if` has identical blocks",
    })
}

#[cfg(test)]
#[path = "tests/if_same_then_else.rs"]
mod tests;
