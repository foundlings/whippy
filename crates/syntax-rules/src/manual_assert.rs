//! A direct panic in a simple if branch can be written as an assertion.
use ra_ap_syntax::{
    AstNode, AstToken, TextRange,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_assert",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(branch: &ast::IfExpr) -> Option<Candidate> {
    if branch.else_branch().is_some() {
        return None;
    }
    let condition = branch.condition()?;
    if matches!(&condition, ast::Expr::LetExpr(_))
        || condition.syntax().text().to_string().contains('\n')
        || branch.syntax().ancestors().skip(1).any(|ancestor| {
            ancestor
                .children()
                .filter_map(ast::MacroRules::cast)
                .any(|definition| {
                    definition.name().is_some_and(|name| name.text() == "panic")
                        && definition.syntax().text_range().start()
                            < branch.syntax().text_range().start()
                })
        })
    {
        return None;
    }
    let block = branch.then_branch()?;
    let statements = block.stmt_list()?;
    let (first, has_extra) = {
        let mut written = statements.statements();
        (written.next(), written.next().is_some())
    };
    if has_extra {
        return None;
    }
    let expression = match first {
        Some(ast::Stmt::ExprStmt(statement)) => statement.expr()?,
        Some(_) => return None,
        None => statements.tail_expr()?,
    };
    let ast::Expr::MacroExpr(expression) = expression else {
        return None;
    };
    let call = expression.macro_call()?;
    if call.path()?.as_single_name_ref()?.text() != "panic" {
        return None;
    }
    let tokens: Vec<_> = call
        .token_tree()?
        .syntax()
        .children_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .collect();
    let [message] = tokens.as_slice() else {
        return None;
    };
    if !ast::String::can_cast(message.kind()) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(
            branch.if_token()?.text_range().start(),
            branch.syntax().text_range().end(),
        ),
        message: "only a `panic!` in `if`-then statement",
    })
}

#[cfg(test)]
#[path = "tests/manual_assert.rs"]
mod tests;
