use crate::string_sites::{fact, item, method, range, Site};
use ra_ap_syntax::{AstNode, ast::{self, HasArgList}};
use whippy_evidence::{StandardItem, StringFact};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint { name: "clippy::char_indices_as_byte_indices", groups: &["clippy::correctness", "clippy::default"], default: whippy_levels::Level::Deny };

pub(crate) fn lower(node: &ra_ap_syntax::SyntaxNode) -> Vec<Site> {
    let Some(loop_expr) = ast::ForExpr::cast(node.clone()) else { return Vec::new(); };
    let Some(iterable) = loop_expr.iterable() else { return Vec::new(); };
    let Some(enumerate) = method(iterable, &["enumerate"], 0) else { return Vec::new(); };
    let Some(enumerate_receiver) = enumerate.receiver() else { return Vec::new(); };
    let Some(chars) = method(enumerate_receiver, &["chars"], 0) else { return Vec::new(); };
    let Some(receiver) = chars.receiver() else { return Vec::new(); };
    if !matches!(&receiver, ast::Expr::PathExpr(_)) { return Vec::new(); }
    let Some(pattern) = loop_expr.pat() else { return Vec::new(); };
    let Some(first) = pattern.syntax().descendants().filter_map(ast::IdentPat::cast).next() else { return Vec::new(); };
    let Some(name) = first.name() else { return Vec::new(); };
    let Some(body) = loop_expr.body() else { return Vec::new(); };
    let receiver_name = receiver.syntax().text().to_string();
    let body_text = body.syntax().text().to_string();
    if body_text.contains(&format!("{receiver_name} =")) || body.syntax().descendants().filter_map(ast::IdentPat::cast).any(|binding| binding.name().is_some_and(|name| name.text().to_string() == receiver_name)) { return Vec::new(); }
    let mut sites = Vec::new();
    for index in body.syntax().descendants().filter_map(ast::IndexExpr::cast) {
        let Some(base) = index.base() else { continue; };
        if base.syntax().text() != receiver.syntax().text() { continue; }
        let Some(ast::Expr::RangeExpr(range_expr)) = index.index() else { continue; };
        let Some(start) = range_expr.start() else { continue; };
        if start.syntax().text() != name.syntax().text() { continue; }
        sites.push(Site::new(&LINT, range(&start), "indexing into a string with a character position where a byte index is expected", [fact(&enumerate, StringFact::IteratorMethod), fact(&chars, StringFact::StringOrStrMethod), fact(&receiver, StringFact::StringLike), item(&enumerate, StandardItem::IteratorMethod)]));
    }
    sites
}

#[cfg(test)]
#[path = "tests/char_indices_as_byte_indices.rs"]
mod tests;
