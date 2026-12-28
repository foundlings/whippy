//! Nested plain assignments inside parentheses or single-expression blocks.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::multi_assignments",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

use crate::{
    assignment_syntax::Assignment,
    tail_position::{lexical_block, unparenthesized},
};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    let Some(assignment) = Assignment::lower(node).filter(Assignment::plain) else {
        return;
    };
    for side in [assignment.target, assignment.value] {
        if nested(side) {
            candidates.push(Candidate {
                lint: &LINT,
                range: assignment.range,
                message: "assignments don't nest intuitively",
            });
        }
    }
}

fn nested(mut side: ast::Expr) -> bool {
    loop {
        let Some(expression) = unparenthesized(side) else {
            return false;
        };
        if let ast::Expr::BlockExpr(block) = expression {
            let Some(list) = block
                .stmt_list()
                .filter(|_| lexical_block(&block) && block.label().is_none())
            else {
                return false;
            };
            if list.statements().next().is_some() {
                return false;
            }
            let Some(tail) = list.tail_expr() else {
                return false;
            };
            side = tail;
        } else {
            return Assignment::lower(expression.syntax())
                .is_some_and(|assignment| assignment.plain());
        }
    }
}

#[cfg(test)]
#[path = "tests/multi_assignments.rs"]
mod tests;
