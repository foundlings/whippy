use ra_ap_syntax::{AstNode, AstToken, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::doc_include_without_cfg",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::Attr::can_cast(node.kind()) {
        return None;
    }
    let attr = ast::Attr::cast(node.clone())?;
    let ast::Meta::KeyValueMeta(value) = attr.meta()? else {
        return None;
    };
    if value.path()?.syntax().text() != "doc" {
        return None;
    }
    let ast::Expr::MacroExpr(expr) = value.expr()? else {
        return None;
    };
    let call = expr.macro_call()?;
    let tokens = call.token_tree()?;
    tokens
        .syntax()
        .children_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .find_map(ast::String::cast)?;
    if call.path()?.syntax().text() != "include_str"
        || !call.syntax().text().to_string().starts_with("include_str!")
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "included a file in documentation unconditionally",
    })
}

#[cfg(test)]
#[path = "tests/doc_include_without_cfg.rs"]
mod tests;
