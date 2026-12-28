//! Detect a standard Vec emptiness loop whose first operation unwraps a pop.
use crate::pattern_sites::ask;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasLoopBody},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_while_let_some",
    groups: &["clippy::style", "clippy::default"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
enum PopSite {
    Local(TextRange),
    Argument(TextRange),
}

pub struct Site {
    pub range: TextRange,
    receiver: Ask,
    pop_site: PopSite,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let loop_expr = ast::WhileExpr::cast(node.clone())?;
        let condition = loop_expr.condition()?;
        let ast::Expr::PrefixExpr(negation) = condition else {
            return None;
        };
        if negation.op_token()?.text() != "!" {
            return None;
        }
        let emptiness = ast::MethodCallExpr::cast(negation.expr()?.syntax().clone())?;
        if emptiness.name_ref()?.text() != "is_empty"
            || emptiness.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let receiver = emptiness.receiver()?;
        let body = loop_expr.loop_body()?.stmt_list()?;
        let first = body.statements().next()?;
        let pop_site = if let Some(local) = ast::LetStmt::cast(first.syntax().clone()) {
            let initializer = local.initializer()?;
            pop_unwrap(&initializer, &receiver)
                .then_some(PopSite::Local(local.syntax().text_range()))?
        } else {
            let statement = ast::ExprStmt::cast(first.syntax().clone())?;
            let expression = statement.expr()?;
            let arguments = if let Some(call) = ast::CallExpr::cast(expression.syntax().clone()) {
                call.arg_list()?.args().collect::<Vec<_>>()
            } else if let Some(call) = ast::MethodCallExpr::cast(expression.syntax().clone()) {
                call.arg_list()?.args().collect::<Vec<_>>()
            } else {
                return None;
            };
            let argument = arguments
                .iter()
                .find(|argument| pop_unwrap(argument, &receiver))?;
            PopSite::Argument(argument.syntax().text_range())
        };
        Some(Self {
            range: match pop_site {
                PopSite::Local(range) | PopSite::Argument(range) => range,
            },
            receiver: ask(&receiver, Want::Type),
            pop_site,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.receiver
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let mut receiver_type = facts.type_of(self.receiver.span)?;
        while let Type::Reference(inner) = receiver_type {
            receiver_type = inner.as_ref();
        }
        if !matches!(
            receiver_type,
            Type::Adt {
                origin: Origin::Builtin,
                path,
                ..
            } if path == "vec::Vec"
        ) {
            return None;
        }
        let range = match self.pop_site {
            PopSite::Local(range) | PopSite::Argument(range) => range,
        };
        Some(Candidate {
            lint: &LINT,
            range,
            message: "you seem to be trying to pop elements from a `Vec` in a loop",
        })
    }
}

fn pop_unwrap(expression: &ast::Expr, receiver: &ast::Expr) -> bool {
    let Some(unwrapper) = ast::MethodCallExpr::cast(expression.syntax().clone()) else {
        return false;
    };
    let Some(name) = unwrapper.name_ref().map(|name| name.text().to_string()) else {
        return false;
    };
    let Some(arguments) = unwrapper.arg_list() else {
        return false;
    };
    let argument_count = arguments.args().count();
    if !((name == "unwrap" && argument_count == 0) || (name == "expect" && argument_count == 1)) {
        return false;
    }
    let Some(pop) = unwrapper
        .receiver()
        .and_then(|receiver| ast::MethodCallExpr::cast(receiver.syntax().clone()))
    else {
        return false;
    };
    if pop.name_ref().is_none_or(|name| name.text() != "pop")
        || pop
            .arg_list()
            .is_none_or(|arguments| arguments.args().next().is_some())
    {
        return false;
    }
    pop.receiver()
        .is_some_and(|value| value.syntax().text() == receiver.syntax().text())
}

/// Syntax-only compatibility for this module's unit tests. Production uses `Site` with worker evidence.
#[cfg(test)]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let site = Site::lower(node)?;
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    let source = function.syntax().text().to_string();
    let receiver = match node
        .ancestors()
        .find_map(ast::WhileExpr::cast)?
        .condition()?
    {
        ast::Expr::PrefixExpr(prefix) => {
            ast::MethodCallExpr::cast(prefix.expr()?.syntax().clone())?
                .receiver()?
                .syntax()
                .text()
                .to_string()
        },
        _ => return None,
    };
    if !source.contains(&format!("{receiver}: Vec<")) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "you seem to be trying to pop elements from a `Vec` in a loop",
    })
}

#[cfg(test)]
#[path = "tests/manual_while_let_some.rs"]
mod tests;
