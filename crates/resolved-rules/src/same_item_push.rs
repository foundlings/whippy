use crate::ask;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasLoopBody},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Definition, Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::same_item_push",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
    receiver: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let loop_ = ast::ForExpr::cast(node.clone())?;
        if !matches!(loop_.pat()?, ast::Pat::WildcardPat(_)) {
            return None;
        }
        let body = loop_.loop_body()?;
        let statements = body.stmt_list()?.statements().collect::<Vec<_>>();
        let [ast::Stmt::ExprStmt(statement)] = statements.as_slice() else {
            return None;
        };
        let call = ast::MethodCallExpr::cast(statement.expr()?.syntax().clone())?;
        if call.name_ref()?.text() != "push" || call.arg_list()?.args().count() != 1 {
            return None;
        }
        if !matches!(call.arg_list()?.args().next()?, ast::Expr::Literal(_)) {
            return None;
        }
        let ast::Expr::PathExpr(receiver) = call.receiver()? else {
            return None;
        };
        Some(Self {
            range: receiver.syntax().text_range(),
            call: call.syntax().text_range(),
            receiver: receiver.syntax().text_range(),
        })
    }

    pub fn asks(&self, asks: &mut Vec<whippy_evidence::Ask>) {
        asks.extend([
            ask(self.call, Want::Definition),
            ask(self.receiver, Want::Type),
        ]);
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let standard_push = matches!(facts.definition(crate::span(self.call)), Some(Definition::Method { owner: whippy_evidence::Owner::Inherent { origin: Origin::Builtin, path }, name }) if path == "vec::Vec" && name == "push");
        let standard_vector = matches!(facts.type_of(crate::span(self.receiver)), Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "vec::Vec");
        (standard_push && standard_vector).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "it looks like the same item is being pushed into this `Vec`",
        })
    }
}

#[cfg(test)]
#[path = "tests/same_item_push.rs"]
mod tests;
