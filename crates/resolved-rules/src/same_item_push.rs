use crate::ask;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasLoopBody},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Definition, Facts, Origin, Type, Want};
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
    value: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let loop_ = ast::ForExpr::cast(node.clone())?;
        if !matches!(loop_.pat()?, ast::Pat::WildcardPat(_)) {
            return None;
        }
        let body = loop_.loop_body()?;
        let list = body.stmt_list()?;
        if list.tail_expr().is_some() {
            return None;
        }
        let mut binding_seen = false;
        let mut call = None;
        for statement in list.statements() {
            match statement {
                ast::Stmt::LetStmt(binding) if !binding_seen && call.is_none() => {
                    let ast::Pat::IdentPat(name) = binding.pat()? else {
                        return None;
                    };
                    if name.mut_token().is_some()
                        || name.ref_token().is_some()
                        || name.pat().is_some()
                        || binding.let_else().is_some()
                    {
                        return None;
                    }
                    let initializer = binding.initializer()?;
                    if !matches!(initializer, ast::Expr::Literal(_) | ast::Expr::PathExpr(_)) {
                        return None;
                    }
                    binding_seen = true;
                },
                ast::Stmt::ExprStmt(statement) if call.is_none() => {
                    call = Some(ast::MethodCallExpr::cast(
                        statement.expr()?.syntax().clone(),
                    )?);
                },
                _ => return None,
            }
        }
        let call = call?;
        if call.name_ref()?.text() != "push" || call.arg_list()?.args().count() != 1 {
            return None;
        }
        let value = call.arg_list()?.args().next()?;
        if !matches!(value, ast::Expr::Literal(_) | ast::Expr::PathExpr(_)) {
            return None;
        }
        let ast::Expr::PathExpr(receiver) = call.receiver()? else {
            return None;
        };
        Some(Self {
            range: receiver.syntax().text_range(),
            call: call.syntax().text_range(),
            receiver: receiver.syntax().text_range(),
            value: value.syntax().text_range(),
        })
    }

    pub fn asks(&self, asks: &mut Vec<whippy_evidence::Ask>) {
        asks.extend([
            ask(self.call, Want::Definition),
            ask(self.receiver, Want::Type),
            ask(self.value, Want::RepeatedPushValue),
        ]);
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let standard_push = matches!(facts.definition(crate::span(self.call)), Some(Definition::Method { owner: whippy_evidence::Owner::Inherent { origin: Origin::Builtin, path }, name }) if path == "vec::Vec" && name == "push");
        let standard_vector = matches!(facts.type_of(crate::span(self.receiver)), Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "vec::Vec");
        let repeatable_value = matches!(
            facts.answer(crate::span(self.value), Want::RepeatedPushValue),
            Some(Answer::Holds(true))
        );
        (standard_push && standard_vector && repeatable_value).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "it looks like the same item is being pushed into this `Vec`",
        })
    }
}

#[cfg(test)]
#[path = "tests/same_item_push.rs"]
mod tests;
