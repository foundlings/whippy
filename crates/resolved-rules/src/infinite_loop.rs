//! Request exit evidence for written synchronous loop expressions.
use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::infinite_loop",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    expression: TextRange,
}

fn written_sync_owner(node: &SyntaxNode) -> Option<bool> {
    for owner in node.ancestors().skip(1) {
        let output = if let Some(closure) = ast::ClosureExpr::cast(owner.clone()) {
            if closure.async_token().is_some() || closure.gen_token().is_some() {
                return Some(false);
            }
            closure.ret_type()
        } else if let Some(function) = ast::Fn::cast(owner.clone()) {
            if function.async_token().is_some() || function.gen_token().is_some() {
                return Some(false);
            }
            function.ret_type()
        } else {
            if ast::BlockExpr::cast(owner.clone()).is_some_and(|block| {
                matches!(
                    block.modifier(),
                    Some(
                        ast::BlockModifier::Async(_)
                            | ast::BlockModifier::AsyncGen(_)
                            | ast::BlockModifier::Gen(_)
                            | ast::BlockModifier::Const(_)
                    )
                )
            }) || ast::Item::can_cast(owner.kind())
            {
                return Some(false);
            }
            continue;
        };
        return Some(!matches!(
            output.and_then(|ret| ret.ty()),
            Some(ast::Type::NeverType(_))
        ));
    }
    None
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::LoopExpr::can_cast(node.kind()) || written_sync_owner(node) != Some(true) {
            return None;
        }
        Some(Self {
            range: code_range(node),
            expression: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.expression, Want::InfiniteLoop)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "infinite loop detected",
            })
    }
}
