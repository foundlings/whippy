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
    if has_extra || (first.is_some() && statements.tail_expr().is_some()) {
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
    let tree = call.token_tree()?;
    let mut tokens = tree
        .syntax()
        .children_with_tokens()
        .filter(|element| !element.kind().is_trivia());
    // The token tree includes its opening and closing delimiters.
    let _open = tokens.next()?.into_token()?;
    let message = tokens.next()?.into_token()?;
    let _close = tokens.next()?.into_token()?;
    if tokens.next().is_some() || !ast::String::can_cast(message.kind()) {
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
