use ra_ap_syntax::ast::HasArgList;
use ra_ap_syntax::{AstNode, Edition, ast};

/// Build the direct replacement for a default display of one function result.
pub fn replacement(tree: &ast::TokenTree) -> Option<String> {
    let parsed = ast::Expr::parse(
        &format!("k#format_args{}", tree.syntax().text()),
        Edition::CURRENT,
    );
    if !parsed.errors().is_empty() {
        return None;
    }
    let ast::Expr::FormatArgsExpr(arguments) = parsed.tree() else {
        return None;
    };
    let template = arguments.template()?;
    if template.syntax().text().to_string() != r#""{}""# {
        return None;
    }
    let mut operands = arguments.args();
    let expression = operands.next()?.expr()?;
    if operands.next().is_some() {
        return None;
    }
    let ast::Expr::CallExpr(call) = expression.clone() else {
        return None;
    };
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    if path.path()?.as_single_name_ref().is_none() || call.arg_list()?.args().next().is_some() {
        return None;
    }
    Some(format!("{}.to_string()", expression.syntax().text()))
}

#[cfg(test)]
#[path = "tests/forward_format.rs"]
mod tests;
