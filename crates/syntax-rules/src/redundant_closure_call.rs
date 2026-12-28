//! Report immediately invoked closures with no parameters and no early exits.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_closure_call",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::CallExpr::cast(node.clone())?;
    let callee = call.expr()?;
    if let ast::Expr::ParenExpr(ref paren) = callee
        && let Some(ast::Expr::ClosureExpr(closure)) = paren.expr()
    {
        let body = closure.body()?.syntax().text().to_string();
        if body.contains("return") || body.contains("?") {
            return None;
        }
    } else {
        let ast::Expr::PathExpr(path) = callee else {
            return None;
        };
        let name = path.path()?.syntax().text().to_string();
        let block = node.ancestors().find_map(ast::BlockExpr::cast)?;
        let block_text = block.syntax().text().to_string();
        let closure_decl = format!("let {name} = ||");
        if !block_text.contains(&closure_decl)
            || block_text.matches(&format!("{name}(")).count() != 1
        {
            return None;
        }
    }
    Some(Candidate {
        lint: &LINT,
        range: call.syntax().text_range(),
        message: "try not to call a closure in the expression where it is declared",
    })
}

#[cfg(test)]
#[path = "tests/redundant_closure_call.rs"]
mod tests;
