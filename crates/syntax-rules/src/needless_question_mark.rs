//! A written return that reconstructs the same Option or Result it unwraps.
use crate::tail_position::{self, Boundary, Position, unparenthesized};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_question_mark",
    groups: &["clippy::complexity", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
enum Constructor {
    Some,
    Ok,
}

#[derive(Clone, Copy)]
pub struct Wrapping {
    pub range: TextRange,
    constructor: Constructor,
}

fn explicit_return(node: &SyntaxNode) -> bool {
    let mut current = node.clone();
    let returning = loop {
        let Some(parent) = current.parent() else {
            return false;
        };
        if ast::ReturnExpr::can_cast(parent.kind()) {
            break parent;
        }
        if !ast::ParenExpr::can_cast(parent.kind()) {
            return false;
        }
        current = parent;
    };
    // A question mark inside a try block targets the try block, even in a return operand.
    for owner in returning.ancestors().skip(1) {
        if ast::Fn::can_cast(owner.kind()) || ast::ClosureExpr::can_cast(owner.kind()) {
            return true;
        }
        if let Some(block) = ast::BlockExpr::cast(owner) {
            if block.try_block_modifier().is_some() {
                return false;
            }
            if block.async_token().is_some() {
                return block.gen_token().is_none();
            }
        }
    }
    false
}

impl Wrapping {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        let constructor = match callee.path()?.segment()?.name_ref()?.text() {
            "Some" => Constructor::Some,
            "Ok" => Constructor::Ok,
            _ => return None,
        };
        let mut args = call.arg_list()?.args();
        if !matches!(unparenthesized(args.next()?)?, ast::Expr::TryExpr(_)) || args.next().is_some()
        {
            return None;
        }
        if !explicit_return(node)
            && !matches!(
                tail_position::boundary(node, Position::Value),
                Some(Boundary::Return)
            )
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            constructor,
        })
    }

    #[must_use]
    pub fn question(self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::NeedlessQuestionMark,
        }
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        if !matches!(
            facts.answer(question.span, question.want),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.constructor {
                Constructor::Some => "enclosing `Some` and `?` operator are unneeded",
                Constructor::Ok => "enclosing `Ok` and `?` operator are unneeded",
            },
        })
    }
}

#[cfg(test)]
#[path = "tests/needless_question_mark.rs"]
mod tests;
